//! Fixed-capacity in-memory series for real-time graphs (ADR-0005).

use std::collections::VecDeque;

use crate::sample::GroupSample;

/// Samples kept for CPU, memory, and network series (2 s foreground ticks).
pub const SERIES_SAMPLES: usize = 180;
/// Samples kept for the thermal series (5 s foreground ticks).
pub const THERMAL_SAMPLES: usize = 60;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RingBuffer<T> {
    data: VecDeque<T>,
    capacity: usize,
}

impl<T> RingBuffer<T> {
    pub fn new(capacity: usize) -> Self {
        let capacity = capacity.max(1);
        Self {
            data: VecDeque::with_capacity(capacity),
            capacity,
        }
    }

    pub fn push(&mut self, value: T) {
        if self.data.len() == self.capacity {
            self.data.pop_front();
        }
        self.data.push_back(value);
    }

    pub fn len(&self) -> usize {
        self.data.len()
    }

    pub fn is_empty(&self) -> bool {
        self.data.is_empty()
    }

    pub fn capacity(&self) -> usize {
        self.capacity
    }

    pub fn iter(&self) -> impl Iterator<Item = &T> {
        self.data.iter()
    }

    pub fn latest(&self) -> Option<&T> {
        self.data.back()
    }

    pub fn to_vec(&self) -> Vec<T>
    where
        T: Clone,
    {
        self.data.iter().cloned().collect()
    }
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct SeriesSnapshot {
    pub cpu_pct: Vec<f64>,
    pub memory_pct: Vec<f64>,
    pub net_rx_bps: Vec<f64>,
    pub net_tx_bps: Vec<f64>,
    pub temp_c: Vec<f64>,
}

#[derive(Debug, Clone)]
pub struct SeriesBuffers {
    pub cpu_pct: RingBuffer<f64>,
    pub memory_pct: RingBuffer<f64>,
    pub net_rx_bps: RingBuffer<f64>,
    pub net_tx_bps: RingBuffer<f64>,
    pub temp_c: RingBuffer<f64>,
}

impl SeriesBuffers {
    pub fn new() -> Self {
        Self {
            cpu_pct: RingBuffer::new(SERIES_SAMPLES),
            memory_pct: RingBuffer::new(SERIES_SAMPLES),
            net_rx_bps: RingBuffer::new(SERIES_SAMPLES),
            net_tx_bps: RingBuffer::new(SERIES_SAMPLES),
            temp_c: RingBuffer::new(THERMAL_SAMPLES),
        }
    }

    /// Records only genuinely available values; unavailable fields are not
    /// pushed so graphs do not acquire fake zeroes.
    pub fn observe(&mut self, sample: &GroupSample) {
        match sample {
            GroupSample::CpuRam { cpu, memory } => {
                if let blay_core::model::sensor::SensorValue::Available(cpu_pct) = &cpu.usage_pct {
                    self.cpu_pct.push(*cpu_pct);
                }
                if let (
                    blay_core::model::sensor::SensorValue::Available(used),
                    blay_core::model::sensor::SensorValue::Available(total),
                ) = (&memory.used_bytes, &memory.total_bytes)
                {
                    if *total > 0 {
                        self.memory_pct.push((*used as f64 / *total as f64) * 100.0);
                    }
                }
            }
            GroupSample::Network(network) => {
                if let blay_core::model::sensor::SensorValue::Available(rx) = &network.rx_bps {
                    self.net_rx_bps.push(*rx);
                }
                if let blay_core::model::sensor::SensorValue::Available(tx) = &network.tx_bps {
                    self.net_tx_bps.push(*tx);
                }
            }
            GroupSample::Thermal(thermal) => {
                if let blay_core::model::sensor::SensorValue::Available(celsius) =
                    &thermal.hottest_c
                {
                    self.temp_c.push(*celsius);
                }
            }
            GroupSample::Gpu(_)
            | GroupSample::Battery(_)
            | GroupSample::Storage(_)
            | GroupSample::System(_)
            | GroupSample::Processes(_) => {}
        }
    }

    pub fn snapshot(&self) -> SeriesSnapshot {
        SeriesSnapshot {
            cpu_pct: self.cpu_pct.to_vec(),
            memory_pct: self.memory_pct.to_vec(),
            net_rx_bps: self.net_rx_bps.to_vec(),
            net_tx_bps: self.net_tx_bps.to_vec(),
            temp_c: self.temp_c.to_vec(),
        }
    }
}

impl Default for SeriesBuffers {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ring_overwrites_oldest_and_keeps_order() {
        let mut ring = RingBuffer::new(3);
        assert!(ring.is_empty());
        ring.push(1);
        ring.push(2);
        ring.push(3);
        assert_eq!(ring.to_vec(), vec![1, 2, 3]);
        ring.push(4);
        ring.push(5);
        assert_eq!(ring.len(), 3);
        assert_eq!(ring.capacity(), 3);
        assert_eq!(ring.to_vec(), vec![3, 4, 5]);
        assert_eq!(ring.latest(), Some(&5));
        assert_eq!(ring.iter().copied().collect::<Vec<_>>(), vec![3, 4, 5]);
    }

    #[test]
    fn zero_capacity_is_clamped_to_one() {
        let mut ring = RingBuffer::new(0);
        ring.push("a");
        ring.push("b");
        assert_eq!(ring.capacity(), 1);
        assert_eq!(ring.to_vec(), vec!["b"]);
    }
}
