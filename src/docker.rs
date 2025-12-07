use anyhow::Result;
use bollard::container::{ListContainersOptions, StatsOptions};
use bollard::Docker;
use futures::StreamExt;
use tokio::time::{interval, Duration};

use crate::stats::ContainerStats;

pub struct DockerMonitor {
    docker: Docker,
}

impl DockerMonitor {
    pub fn new() -> Result<Self> {
        let docker = Docker::connect_with_local_defaults()?;
        Ok(Self { docker })
    }

    pub async fn list_containers(&self) -> Result<Vec<(String, String)>> {
        let options = Some(ListContainersOptions::<String> {
            all: false,
            ..Default::default()
        });

        let containers = self.docker.list_containers(options).await?;
        
        Ok(containers
            .into_iter()
            .map(|c| {
                let id = c.id.unwrap_or_default();
                let name = c.names
                    .and_then(|names| names.first().cloned())
                    .unwrap_or_else(|| "unknown".to_string())
                    .trim_start_matches('/')
                    .to_string();
                (id, name)
            })
            .collect())
    }

    pub async fn fetch_stats(&self, container_id: &str) -> Result<Option<ContainerStats>> {
        let options = Some(StatsOptions {
            stream: false,
            one_shot: true,
        });

        let mut stats_stream = self.docker.stats(container_id, options);

        if let Some(Ok(stats)) = stats_stream.next().await {
            // Calculate CPU usage
            let cpu_delta = stats.cpu_stats.cpu_usage.total_usage
                - stats.precpu_stats.cpu_usage.total_usage;
            let system_delta = stats.cpu_stats.system_cpu_usage.unwrap_or(0)
                - stats.precpu_stats.system_cpu_usage.unwrap_or(0);
            let cpu_percent = if system_delta > 0 {
                let num_cpus = stats.cpu_stats.online_cpus.unwrap_or(1) as f64;
                (cpu_delta as f64 / system_delta as f64) * num_cpus * 100.0
            } else {
                0.0
            };

            // Memory usage
            let memory_usage = stats.memory_stats.usage.unwrap_or(0);
            let memory_limit = stats.memory_stats.limit.unwrap_or(0);

            // Network stats
            let (network_rx, network_tx) = if let Some(networks) = stats.networks {
                let rx: u64 = networks.values().map(|n| n.rx_bytes).sum();
                let tx: u64 = networks.values().map(|n| n.tx_bytes).sum();
                (rx, tx)
            } else {
                (0, 0)
            };

            let mut container_stats = ContainerStats::new(
                container_id.to_string(),
                stats.name.trim_start_matches('/').to_string(),
            );
            
            container_stats.status = "running".to_string();
            container_stats.update_cpu(cpu_percent);
            container_stats.update_memory(memory_usage, memory_limit);
            container_stats.network_rx = network_rx;
            container_stats.network_tx = network_tx;

            Ok(Some(container_stats))
        } else {
            Ok(None)
        }
    }

    pub async fn monitor_containers(
        &self,
        tx: tokio::sync::mpsc::UnboundedSender<Vec<ContainerStats>>,
    ) -> Result<()> {
        let mut ticker = interval(Duration::from_secs(2));

        loop {
            ticker.tick().await;

            let containers = self.list_containers().await?;
            let mut all_stats = Vec::new();

            for (id, name) in containers.iter().take(5) {
                if let Ok(Some(stats)) = self.fetch_stats(id).await {
                    all_stats.push(stats);
                } else {
                    // Container not available, push default
                    let mut default_stats = ContainerStats::new(id.clone(), name.clone());
                    default_stats.status = "unavailable".to_string();
                    all_stats.push(default_stats);
                }
            }

            // If we have fewer than 5 containers, pad with empty ones
            while all_stats.len() < 5 {
                let idx = all_stats.len() + 1;
                let mut empty = ContainerStats::new(
                    format!("empty-{}", idx),
                    format!("Container {}", idx),
                );
                empty.status = "not running".to_string();
                all_stats.push(empty);
            }

            if tx.send(all_stats).is_err() {
                break;
            }
        }

        Ok(())
    }
}
