//! Opt-in Developer Companion (100% in-process, zero subprocess or shell
//! spawns per AC-SEC-06, `#![forbid(unsafe_code)]`).
//!
//! - Docker Engine monitoring via local Unix socket (`/var/run/docker.sock`) or
//!   Windows Named Pipe (`\\.\pipe\docker_engine`), read-only by default.
//! - Stopping a container requires explicit user confirmation (`confirmed == true`)
//!   and validated container ID; never deletes files, containers, or volumes.
//! - Pure-Rust `.git` branch & state inspection for registered workspaces.
//! - Fast loopback TCP probe for local development servers.

#![forbid(unsafe_code)]

use std::fs;
use std::io::{Read, Write};
use std::net::{SocketAddr, TcpStream};
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use blay_core::model::companion::{DeveloperConfig, DeveloperWorkspace};
use serde::{Deserialize, Serialize};

#[cfg(unix)]
const DOCKER_TIMEOUT: Duration = Duration::from_secs(2);
const PORT_PROBE_TIMEOUT: Duration = Duration::from_millis(45);
const MAX_CONTAINERS_STATS: usize = 8;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DockerContainerInfo {
    pub id: String,
    pub short_id: String,
    pub name: String,
    pub image: String,
    pub state: String,
    pub status_text: String,
    pub uptime_hours: f64,
    pub cpu_pct: Option<f64>,
    pub ram_mb: Option<f64>,
    pub warning_long_running: bool,
    pub warning_high_ram: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DockerDiskUsage {
    pub images_mb: f64,
    pub containers_mb: f64,
    pub volumes_mb: f64,
    pub total_mb: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DockerSnapshot {
    pub available: bool,
    pub error: Option<String>,
    pub running_count: u32,
    pub containers: Vec<DockerContainerInfo>,
    pub disk_usage: Option<DockerDiskUsage>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GitWorkspaceStatus {
    pub id: String,
    pub name: String,
    pub path: String,
    pub exists: bool,
    pub is_git_repo: bool,
    pub branch: Option<String>,
    pub detached_head: bool,
    pub merge_or_rebase: bool,
    pub last_activity_unix: Option<i64>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DevServerStatus {
    pub port: u16,
    pub label: String,
    pub listening: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DeveloperSnapshot {
    pub enabled: bool,
    pub docker: DockerSnapshot,
    pub workspaces: Vec<GitWorkspaceStatus>,
    pub dev_servers: Vec<DevServerStatus>,
    pub recommendations: Vec<String>,
    pub sampled_at: i64,
}

/// Validates a Docker container ID (strict hex 12..=64 chars) to prevent path
/// injection into local Docker Engine API requests.
pub fn is_valid_container_id(id: &str) -> bool {
    (12..=64).contains(&id.len()) && id.bytes().all(|b| b.is_ascii_hexdigit())
}

pub fn probe_developer_snapshot(
    config: &DeveloperConfig,
    workspaces: &[DeveloperWorkspace],
    now_unix: i64,
) -> DeveloperSnapshot {
    if !config.enabled {
        return DeveloperSnapshot {
            enabled: false,
            docker: DockerSnapshot {
                available: false,
                error: None,
                running_count: 0,
                containers: Vec::new(),
                disk_usage: None,
            },
            workspaces: Vec::new(),
            dev_servers: Vec::new(),
            recommendations: Vec::new(),
            sampled_at: now_unix,
        };
    }

    let docker = if config.docker_enabled {
        probe_docker(config, now_unix)
    } else {
        DockerSnapshot {
            available: false,
            error: Some("docker_disabled".to_owned()),
            running_count: 0,
            containers: Vec::new(),
            disk_usage: None,
        }
    };

    let git_statuses: Vec<GitWorkspaceStatus> =
        workspaces.iter().map(inspect_git_workspace).collect();

    let mut ports = config.dev_ports.clone();
    for ws in workspaces {
        for &p in &ws.dev_ports {
            if p >= 1024 && !ports.contains(&p) {
                ports.push(p);
            }
        }
    }
    ports.truncate(20);
    let dev_servers: Vec<DevServerStatus> = ports.into_iter().map(probe_local_port).collect();

    let mut recommendations = Vec::new();
    for c in &docker.containers {
        if c.warning_high_ram {
            recommendations.push(format!(
                "Container '{}' memakai {:.0} MB RAM (di atas batas {} MB) — pertimbangkan untuk menghentikan jika sedang tidak dipakai.",
                c.name,
                c.ram_mb.unwrap_or(0.0),
                config.high_ram_mb_threshold
            ));
        } else if c.warning_long_running {
            recommendations.push(format!(
                "Container '{}' sudah berjalan {:.1} jam — tinjau apakah masih dibutuhkan.",
                c.name, c.uptime_hours
            ));
        }
    }

    DeveloperSnapshot {
        enabled: true,
        docker,
        workspaces: git_statuses,
        dev_servers,
        recommendations,
        sampled_at: now_unix,
    }
}

/// Stops a running Docker container ONLY when `confirmed == true` and the
/// container ID passes strict hex validation. Never removes data or volumes.
pub fn stop_docker_container(container_id: &str, confirmed: bool) -> Result<(), String> {
    if !confirmed {
        return Err(
            "Explicit user confirmation is required before stopping a container.".to_owned(),
        );
    }
    if !is_valid_container_id(container_id) {
        return Err("Invalid container ID.".to_owned());
    }
    let path = format!("/containers/{container_id}/stop?t=10");
    let (status, _) = docker_http_request("POST", &path)?;
    if matches!(status, 200 | 204 | 304) {
        Ok(())
    } else {
        Err(format!("Docker Engine returned HTTP {status}"))
    }
}

// ---------------------------------------------------------------------------
// Local Docker Engine API (pure-Rust socket/pipe HTTP/1.1)
// ---------------------------------------------------------------------------

#[cfg(unix)]
fn docker_http_request(method: &str, path: &str) -> Result<(u16, String), String> {
    use std::os::unix::net::UnixStream;

    let socket_path = std::env::var("DOCKER_HOST")
        .ok()
        .and_then(|v| v.strip_prefix("unix://").map(str::to_owned))
        .unwrap_or_else(|| "/var/run/docker.sock".to_owned());

    let mut stream = UnixStream::connect(&socket_path)
        .map_err(|e| format!("Docker socket unreachable ({socket_path}): {e}"))?;
    let _ = stream.set_read_timeout(Some(DOCKER_TIMEOUT));
    let _ = stream.set_write_timeout(Some(DOCKER_TIMEOUT));

    let req = format!(
        "{method} {path} HTTP/1.1\r\nHost: localhost\r\nUser-Agent: blay.me\r\nConnection: close\r\nContent-Length: 0\r\n\r\n"
    );
    stream
        .write_all(req.as_bytes())
        .map_err(|e| format!("Docker write failed: {e}"))?;

    let mut raw = Vec::new();
    let _ = stream.take(2 * 1024 * 1024).read_to_end(&mut raw);
    parse_http_response(&raw)
}

#[cfg(windows)]
fn docker_http_request(method: &str, path: &str) -> Result<(u16, String), String> {
    let mut pipe = fs::OpenOptions::new()
        .read(true)
        .write(true)
        .open(r"\\.\pipe\docker_engine")
        .map_err(|e| format!("Docker named pipe unreachable: {e}"))?;

    let req = format!(
        "{method} {path} HTTP/1.1\r\nHost: localhost\r\nUser-Agent: blay.me\r\nConnection: close\r\nContent-Length: 0\r\n\r\n"
    );
    pipe.write_all(req.as_bytes())
        .map_err(|e| format!("Docker write failed: {e}"))?;

    let mut raw = Vec::new();
    let _ = pipe.take(2 * 1024 * 1024).read_to_end(&mut raw);
    parse_http_response(&raw)
}

#[cfg(not(any(unix, windows)))]
fn docker_http_request(_method: &str, _path: &str) -> Result<(u16, String), String> {
    Err("Docker local socket is not supported on this OS".to_owned())
}

fn parse_http_response(raw: &[u8]) -> Result<(u16, String), String> {
    let text = String::from_utf8_lossy(raw);
    let Some((head, body)) = text.split_once("\r\n\r\n") else {
        return Err("Malformed HTTP response from Docker Engine".to_owned());
    };
    let status = head
        .lines()
        .next()
        .and_then(|line| line.split_whitespace().nth(1))
        .and_then(|code| code.parse::<u16>().ok())
        .unwrap_or(500);

    let is_chunked = head.lines().any(|line| {
        line.to_ascii_lowercase()
            .contains("transfer-encoding: chunked")
    });
    let decoded = if is_chunked {
        decode_chunked_body(body)
    } else {
        body.to_owned()
    };
    Ok((status, decoded))
}

fn decode_chunked_body(input: &str) -> String {
    let mut out = String::new();
    let mut rest = input;
    while let Some((size_line, after_size)) = rest.split_once("\r\n") {
        let hex = size_line.split(';').next().unwrap_or("").trim();
        let Ok(len) = usize::from_str_radix(hex, 16) else {
            break;
        };
        if len == 0 {
            break;
        }
        if after_size.len() < len {
            out.push_str(after_size);
            break;
        }
        out.push_str(&after_size[..len]);
        rest = after_size[len..]
            .strip_prefix("\r\n")
            .unwrap_or(&after_size[len..]);
    }
    out
}

#[derive(Deserialize)]
struct RawContainer {
    #[serde(rename = "Id")]
    id: String,
    #[serde(rename = "Names", default)]
    names: Vec<String>,
    #[serde(rename = "Image", default)]
    image: String,
    #[serde(rename = "State", default)]
    state: String,
    #[serde(rename = "Status", default)]
    status: String,
    #[serde(rename = "Created", default)]
    created: i64,
}

#[derive(Deserialize)]
struct RawStats {
    memory_stats: Option<RawMemStats>,
    cpu_stats: Option<RawCpuStats>,
    precpu_stats: Option<RawCpuStats>,
}

#[derive(Deserialize)]
struct RawMemStats {
    usage: Option<u64>,
}

#[derive(Deserialize)]
struct RawCpuStats {
    cpu_usage: Option<RawCpuUsage>,
    system_cpu_usage: Option<u64>,
    online_cpus: Option<u64>,
}

#[derive(Deserialize)]
struct RawCpuUsage {
    total_usage: Option<u64>,
}

#[derive(Deserialize)]
struct RawSystemDf {
    #[serde(rename = "Images", default)]
    images: Vec<RawDfItem>,
    #[serde(rename = "Containers", default)]
    containers: Vec<RawDfContainer>,
    #[serde(rename = "Volumes", default)]
    volumes: Vec<RawDfVolume>,
}

#[derive(Deserialize)]
struct RawDfItem {
    #[serde(rename = "Size", default)]
    size: i64,
}

#[derive(Deserialize)]
struct RawDfContainer {
    #[serde(rename = "SizeRw", default)]
    size_rw: i64,
}

#[derive(Deserialize)]
struct RawDfVolume {
    #[serde(rename = "UsageData")]
    usage_data: Option<RawDfItem>,
}

fn probe_docker(config: &DeveloperConfig, now_unix: i64) -> DockerSnapshot {
    let (status, body) = match docker_http_request("GET", "/containers/json") {
        Ok(res) => res,
        Err(err) => {
            return DockerSnapshot {
                available: false,
                error: Some(err),
                running_count: 0,
                containers: Vec::new(),
                disk_usage: None,
            };
        }
    };
    if status != 200 {
        return DockerSnapshot {
            available: false,
            error: Some(format!("Docker API status {status}")),
            running_count: 0,
            containers: Vec::new(),
            disk_usage: None,
        };
    }

    let raw_list: Vec<RawContainer> = serde_json::from_str(&body).unwrap_or_default();
    let running_count = raw_list.len() as u32;
    let mut containers = Vec::with_capacity(raw_list.len());

    for (idx, item) in raw_list.into_iter().enumerate() {
        let name = item
            .names
            .first()
            .map(|n| n.trim_start_matches('/').to_owned())
            .unwrap_or_else(|| item.id.chars().take(12).collect());
        let short_id: String = item.id.chars().take(12).collect();
        let uptime_hours = ((now_unix - item.created).max(0) as f64) / 3600.0;

        let (cpu_pct, ram_mb) = if idx < MAX_CONTAINERS_STATS && is_valid_container_id(&item.id) {
            fetch_container_stats(&item.id)
        } else {
            (None, None)
        };

        let warning_long_running = uptime_hours >= f64::from(config.long_running_hours_threshold);
        let warning_high_ram =
            ram_mb.is_some_and(|mb| mb >= f64::from(config.high_ram_mb_threshold));

        containers.push(DockerContainerInfo {
            id: item.id,
            short_id,
            name,
            image: item.image,
            state: item.state,
            status_text: item.status,
            uptime_hours,
            cpu_pct,
            ram_mb,
            warning_long_running,
            warning_high_ram,
        });
    }

    let disk_usage = fetch_docker_disk_usage();

    DockerSnapshot {
        available: true,
        error: None,
        running_count,
        containers,
        disk_usage,
    }
}

fn fetch_container_stats(id: &str) -> (Option<f64>, Option<f64>) {
    let path = format!("/containers/{id}/stats?stream=false&one-shot=true");
    let Ok((200, body)) = docker_http_request("GET", &path) else {
        return (None, None);
    };
    let Ok(stats) = serde_json::from_str::<RawStats>(&body) else {
        return (None, None);
    };
    let ram_mb = stats
        .memory_stats
        .and_then(|m| m.usage)
        .map(|bytes| bytes as f64 / (1024.0 * 1024.0));

    let cpu_pct = match (stats.cpu_stats, stats.precpu_stats) {
        (Some(cur), Some(pre)) => {
            let cur_cpu = cur.cpu_usage.and_then(|c| c.total_usage).unwrap_or(0);
            let pre_cpu = pre.cpu_usage.and_then(|c| c.total_usage).unwrap_or(0);
            let cur_sys = cur.system_cpu_usage.unwrap_or(0);
            let pre_sys = pre.system_cpu_usage.unwrap_or(0);
            let cpus = cur.online_cpus.unwrap_or(1).max(1) as f64;
            let cpu_delta = cur_cpu.saturating_sub(pre_cpu) as f64;
            let sys_delta = cur_sys.saturating_sub(pre_sys) as f64;
            if sys_delta > 0.0 {
                Some(((cpu_delta / sys_delta) * cpus * 100.0).clamp(0.0, 100.0 * cpus))
            } else {
                Some(0.0)
            }
        }
        _ => None,
    };

    (cpu_pct, ram_mb)
}

fn fetch_docker_disk_usage() -> Option<DockerDiskUsage> {
    let (200, body) = docker_http_request("GET", "/system/df").ok()? else {
        return None;
    };
    let df: RawSystemDf = serde_json::from_str(&body).ok()?;
    let to_mb = |bytes: i64| (bytes.max(0) as f64) / (1024.0 * 1024.0);
    let images_mb = to_mb(df.images.iter().map(|i| i.size.max(0)).sum());
    let containers_mb = to_mb(df.containers.iter().map(|c| c.size_rw.max(0)).sum());
    let volumes_mb = to_mb(
        df.volumes
            .iter()
            .filter_map(|v| v.usage_data.as_ref())
            .map(|u| u.size.max(0))
            .sum(),
    );
    Some(DockerDiskUsage {
        images_mb,
        containers_mb,
        volumes_mb,
        total_mb: images_mb + containers_mb + volumes_mb,
    })
}

// ---------------------------------------------------------------------------
// Pure-Rust Git metadata reader (zero external git process spawns)
// ---------------------------------------------------------------------------

fn resolve_git_dir(workspace_path: &Path) -> Option<PathBuf> {
    let dot_git = workspace_path.join(".git");
    if dot_git.is_dir() {
        return Some(dot_git);
    }
    if dot_git.is_file() {
        let text = fs::read_to_string(&dot_git).ok()?;
        let rel = text.trim().strip_prefix("gitdir:")?.trim();
        let candidate = Path::new(rel);
        return Some(if candidate.is_absolute() {
            candidate.to_path_buf()
        } else {
            workspace_path.join(candidate)
        });
    }
    None
}

pub fn inspect_git_workspace(ws: &DeveloperWorkspace) -> GitWorkspaceStatus {
    let path = Path::new(&ws.path);
    if !path.is_dir() {
        return GitWorkspaceStatus {
            id: ws.id.clone(),
            name: ws.name.clone(),
            path: ws.path.clone(),
            exists: false,
            is_git_repo: false,
            branch: None,
            detached_head: false,
            merge_or_rebase: false,
            last_activity_unix: None,
        };
    }
    let Some(git_dir) = resolve_git_dir(path) else {
        return GitWorkspaceStatus {
            id: ws.id.clone(),
            name: ws.name.clone(),
            path: ws.path.clone(),
            exists: true,
            is_git_repo: false,
            branch: None,
            detached_head: false,
            merge_or_rebase: false,
            last_activity_unix: None,
        };
    };

    let head = fs::read_to_string(git_dir.join("HEAD")).unwrap_or_default();
    let trimmed = head.trim();
    let (branch, detached_head) = if let Some(ref_name) = trimmed.strip_prefix("ref: ") {
        let clean = ref_name
            .strip_prefix("refs/heads/")
            .unwrap_or(ref_name)
            .to_owned();
        (Some(clean), false)
    } else if !trimmed.is_empty() {
        (Some(trimmed.chars().take(8).collect()), true)
    } else {
        (None, false)
    };

    let merge_or_rebase = git_dir.join("MERGE_HEAD").exists()
        || git_dir.join("rebase-merge").exists()
        || git_dir.join("rebase-apply").exists();

    let last_activity_unix = fs::metadata(git_dir.join("index"))
        .or_else(|_| fs::metadata(git_dir.join("HEAD")))
        .ok()
        .and_then(|meta| meta.modified().ok())
        .and_then(|t: SystemTime| t.duration_since(UNIX_EPOCH).ok())
        .map(|d| d.as_secs() as i64);

    GitWorkspaceStatus {
        id: ws.id.clone(),
        name: ws.name.clone(),
        path: ws.path.clone(),
        exists: true,
        is_git_repo: true,
        branch,
        detached_head,
        merge_or_rebase,
        last_activity_unix,
    }
}

// ---------------------------------------------------------------------------
// Fast local development server port probe
// ---------------------------------------------------------------------------

fn port_label(port: u16) -> &'static str {
    match port {
        1420 => "Tauri / Vite",
        3000 => "Next / Node",
        3306 => "MySQL",
        4200 => "Angular",
        5173 => "Vite",
        5432 => "PostgreSQL",
        6379 => "Redis",
        8000 => "API / Laravel / Python",
        8080 => "HTTP / Go",
        27017 => "MongoDB",
        _ => "Local Server",
    }
}

pub fn probe_local_port(port: u16) -> DevServerStatus {
    let addr = SocketAddr::from(([127, 0, 0, 1], port));
    let listening = TcpStream::connect_timeout(&addr, PORT_PROBE_TIMEOUT).is_ok();
    DevServerStatus {
        port,
        label: port_label(port).to_owned(),
        listening,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn container_id_validation_rejects_traversal_and_shell_chars() {
        assert!(is_valid_container_id("a1b2c3d4e5f6"));
        assert!(!is_valid_container_id("short"));
        assert!(!is_valid_container_id("../etc/passwd"));
        assert!(!is_valid_container_id("abc;rm -rf /"));
    }

    #[test]
    fn stop_container_requires_explicit_confirmation() {
        let err = stop_docker_container("a1b2c3d4e5f6", false).unwrap_err();
        assert!(err.contains("confirmation"));
    }

    #[test]
    fn git_workspace_reader_parses_branch_without_spawning_git() {
        let dir = std::env::temp_dir().join(format!("blay-dev-git-test-{}", std::process::id()));
        let git_dir = dir.join(".git");
        fs::create_dir_all(&git_dir).unwrap();
        fs::write(git_dir.join("HEAD"), "ref: refs/heads/feat/blay-sense\n").unwrap();

        let ws = DeveloperWorkspace {
            id: "ws-1".to_owned(),
            name: "demo".to_owned(),
            path: dir.to_string_lossy().into_owned(),
            dev_ports: vec![],
        };
        let status = inspect_git_workspace(&ws);
        assert!(status.exists);
        assert!(status.is_git_repo);
        assert_eq!(status.branch.as_deref(), Some("feat/blay-sense"));
        assert!(!status.detached_head);
        assert!(!status.merge_or_rebase);

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn chunked_http_decoder_reconstructs_json_body() {
        let decoded = decode_chunked_body("7\r\n{\"ok\":1\r\n1\r\n}\r\n0\r\n\r\n");
        assert_eq!(decoded, "{\"ok\":1}");
    }
}
