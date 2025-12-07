use serde::{Deserialize, Serialize};
use std::collections::VecDeque;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ContainerStats {
    pub id: String,
    pub name: String,
    pub status: String,
    pub cpu_usage: f64,
    pub memory_usage: u64,
    pub memory_limit: u64,
    pub network_rx: u64,
    pub network_tx: u64,
    pub cpu_history: VecDeque<f64>,
    pub memory_history: VecDeque<u64>,
}

impl ContainerStats {
    pub fn new(id: String, name: String) -> Self {
        Self {
            id,
            name,
            status: "unknown".to_string(),
            cpu_usage: 0.0,
            memory_usage: 0,
            memory_limit: 0,
            network_rx: 0,
            network_tx: 0,
            cpu_history: VecDeque::with_capacity(60),
            memory_history: VecDeque::with_capacity(60),
        }
    }

    pub fn update_cpu(&mut self, cpu: f64) {
        self.cpu_usage = cpu;
        if self.cpu_history.len() >= 60 {
            self.cpu_history.pop_front();
        }
        self.cpu_history.push_back(cpu);
    }

    pub fn update_memory(&mut self, usage: u64, limit: u64) {
        self.memory_usage = usage;
        self.memory_limit = limit;
        if self.memory_history.len() >= 60 {
            self.memory_history.pop_front();
        }
        self.memory_history.push_back(usage);
    }

    pub fn memory_percent(&self) -> f64 {
        if self.memory_limit == 0 {
            0.0
        } else {
            (self.memory_usage as f64 / self.memory_limit as f64) * 100.0
        }
    }

    pub fn format_bytes(bytes: u64) -> String {
        const KB: u64 = 1024;
        const MB: u64 = KB * 1024;
        const GB: u64 = MB * 1024;

        if bytes >= GB {
            format!("{:.2} GB", bytes as f64 / GB as f64)
        } else if bytes >= MB {
            format!("{:.2} MB", bytes as f64 / MB as f64)
        } else if bytes >= KB {
            format!("{:.2} KB", bytes as f64 / KB as f64)
        } else {
            format!("{} B", bytes)
        }
    }
}
