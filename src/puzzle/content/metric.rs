use crate::puzzle::{CompareMode, DiffKind, Difference};
use rand::Rng;

type MutationFn =
    dyn Fn(&[String], usize, &mut dyn FnMut(u32) -> u32) -> Option<(String, DiffKind, String)>;

pub fn get_templates() -> Vec<Vec<&'static str>> {
    vec![
        // top-like process table
        vec![
            "  PID USER      %CPU  %MEM    VSZ    RSS COMMAND",
            " 1234 root       2.3   1.2  45832  12456 systemd",
            " 2345 www-data   8.5   3.4 125680  34892 nginx",
            " 3456 postgres  12.1   8.7 298456  89324 postgres",
            " 4567 app        5.6   4.2 189234  43567 python3",
            " 5678 redis      1.8   2.1  67890  21456 redis-server",
            " 6789 app        3.2   1.5  98765  15432 celery",
            " 7890 root       0.5   0.3  34567   3456 cron",
            " 8901 app        0.1   0.8  56789   8234 gunicorn",
        ],
        // kubectl top pods
        vec![
            "NAMESPACE     NAME                        CPU(cores)  MEMORY(bytes)",
            "production    web-frontend-7b8d9f-abc     120m        256Mi",
            "production    web-frontend-7b8d9f-def     115m        248Mi",
            "production    web-frontend-7b8d9f-ghi     118m        252Mi",
            "production    api-server-5c6d7e-jkl       450m        512Mi",
            "production    api-server-5c6d7e-mno       430m        498Mi",
            "production    worker-batch-9a0b1c-pqr     280m        384Mi",
            "production    redis-cache-3d4e5f-stu      85m         128Mi",
            "production    postgres-primary-0          320m        1024Mi",
            "production    postgres-replica-0          180m        896Mi",
            "monitoring    prometheus-0                200m        768Mi",
            "monitoring    grafana-6f7g8h-vwx          50m         128Mi",
        ],
        // ASCII bar chart - CPU usage
        vec![
            "=== CPU Usage by Service ===",
            "",
            "web-frontend  [████████████░░░░░░░░] 62%",
            "api-server    [████████████████░░░░] 82%",
            "worker-batch  [██████████░░░░░░░░░░] 51%",
            "redis-cache   [████░░░░░░░░░░░░░░░░] 22%",
            "postgres-pri  [██████████████░░░░░░] 71%",
            "postgres-rep  [████████░░░░░░░░░░░░] 42%",
            "prometheus    [██████░░░░░░░░░░░░░░] 31%",
            "grafana       [██░░░░░░░░░░░░░░░░░░] 12%",
            "",
            "Total cluster CPU: 47% (38/80 cores)",
        ],
        // Histogram - latency distribution
        vec![
            "=== Request Latency Distribution (last 5min) ===",
            "",
            "    0-5ms   ████████████████████████████████ 3200",
            "   5-10ms   ████████████████████ 2000",
            "  10-25ms   ████████████ 1200",
            "  25-50ms   ██████ 600",
            " 50-100ms   ███ 280",
            "100-250ms   █ 95",
            "250-500ms   ▏ 12",
            "   500ms+   ▏ 3",
            "",
            "Total: 7390 requests",
            "P50: 6ms  P90: 28ms  P99: 125ms  P99.9: 380ms",
        ],
        // kubectl get pods
        vec![
            "NAME                          READY   STATUS    RESTARTS   AGE",
            "web-frontend-7b8d9f-abc       2/2     Running   0          3d",
            "web-frontend-7b8d9f-def       2/2     Running   0          3d",
            "web-frontend-7b8d9f-ghi       2/2     Running   0          3d",
            "api-server-5c6d7e-jkl         2/2     Running   0          5d",
            "api-server-5c6d7e-mno         2/2     Running   0          5d",
            "worker-batch-9a0b1c-pqr       1/1     Running   0          2d",
            "redis-cache-3d4e5f-stu        1/1     Running   0          7d",
            "postgres-primary-0            1/1     Running   0          14d",
            "postgres-replica-0            1/1     Running   0          14d",
            "cronjob-cleanup-28450-xyz     0/1     Completed 0          6h",
        ],
        // Docker stats
        vec![
            "CONTAINER ID   NAME            CPU %   MEM USAGE / LIMIT     NET I/O          BLOCK I/O",
            "a1b2c3d4e5f6   web-app         4.52%   234.5MiB / 512MiB     1.23GB / 456MB   12.3MB / 89MB",
            "b2c3d4e5f6a1   api-gateway     2.81%   189.2MiB / 256MiB     987MB / 234MB    5.6MB / 23MB",
            "c3d4e5f6a1b2   postgres        8.34%   456.7MiB / 1GiB       234MB / 567MB    1.2GB / 3.4GB",
            "d4e5f6a1b2c3   redis           1.23%   67.8MiB / 128MiB      456MB / 123MB    2.3MB / 1.2MB",
            "e5f6a1b2c3d4   worker          6.78%   345.6MiB / 512MiB     123MB / 45MB     890MB / 1.2GB",
            "f6a1b2c3d4e5   nginx           0.45%   23.4MiB / 64MiB       2.3GB / 1.8GB    1.2MB / 0B",
            "a1b2c3d4e5f7   monitoring      3.21%   178.9MiB / 256MiB     345MB / 89MB     45MB / 12MB",
        ],
        // Network stats table
        vec![
            "Interface    RX packets   RX bytes     TX packets   TX bytes     RX errors  TX errors",
            "eth0         12456789     15.2 GB      9876543      8.7 GB       0          0",
            "eth1         8765432      10.1 GB      7654321      6.5 GB       0          0",
            "docker0      5432198      4.3 GB       4321987      3.2 GB       12         0",
            "veth-abc     2345678      1.8 GB       1987654      1.5 GB       0          0",
            "veth-def     1234567      0.9 GB       1123456      0.8 GB       0          3",
            "lo           987654       0.5 GB       987654       0.5 GB       0          0",
        ],
    ]
}

pub fn apply_metric_mutations(
    lines: &[String],
    num_diffs: usize,
    mode: CompareMode,
    rng: &mut impl Rng,
) -> (Vec<String>, Vec<Difference>) {
    let mut modified = lines.to_vec();
    let mut differences = Vec::new();
    let mut used: std::collections::HashSet<usize> = std::collections::HashSet::new();

    // Skip header lines (first 1-2 lines often)
    let data_lines: Vec<usize> = lines
        .iter()
        .enumerate()
        .filter(|(i, l)| {
            *i > 0 && !l.trim().is_empty() && !l.starts_with("===") && !l.starts_with("Total")
        })
        .map(|(i, _)| i)
        .collect();

    if data_lines.is_empty() {
        return (modified, differences);
    }

    let strategies: Vec<&MutationFn> = match mode {
        CompareMode::Exact => vec![
            &mutate_metric_value,
            &mutate_status,
            &mutate_bar_graph,
            &mutate_metric_number,
        ],
        CompareMode::Semantic => vec![
            &mutate_metric_anomaly,
            &mutate_status,
            &mutate_metric_number,
            &mutate_metric_format_equiv,
        ],
    };

    let mut attempts = 0;
    while differences.len() < num_diffs && attempts < num_diffs * 15 {
        attempts += 1;
        let idx = data_lines[rng.gen_range(0..data_lines.len())];
        if used.contains(&idx) {
            continue;
        }

        let strat_idx = rng.gen_range(0..strategies.len());
        let mut rng_fn = |max: u32| -> u32 { rng.gen_range(0..max) };
        if let Some((new_line, kind, explanation)) =
            strategies[strat_idx](&modified, idx, &mut rng_fn)
        {
            modified[idx] = new_line;
            used.insert(idx);
            differences.push(Difference {
                line: idx,
                kind,
                explanation,
            });
        }
    }

    differences.sort_by_key(|d| d.line);
    (modified, differences)
}

fn mutate_metric_value(
    lines: &[String],
    idx: usize,
    rng: &mut dyn FnMut(u32) -> u32,
) -> Option<(String, DiffKind, String)> {
    let line = &lines[idx];
    // Find percentage values like "62%" or decimal like "4.52%"
    let bytes = line.as_bytes();
    for i in 0..bytes.len().saturating_sub(1) {
        if bytes[i].is_ascii_digit() {
            let start = i;
            let mut j = i;
            while j < bytes.len() && (bytes[j].is_ascii_digit() || bytes[j] == b'.') {
                j += 1;
            }
            if j < bytes.len() && bytes[j] == b'%' {
                let old_val = &line[start..j];
                if let Ok(n) = old_val.parse::<f64>() {
                    let new_n = if n < 50.0 {
                        n + 30.0 + (rng(20) as f64)
                    } else {
                        n - 20.0 - (rng(15) as f64)
                    };
                    let new_val = if old_val.contains('.') {
                        format!("{:.2}", new_n.max(0.1))
                    } else {
                        format!("{}", new_n.max(1.0) as u32)
                    };
                    let new_line = format!("{}{}%{}", &line[..start], new_val, &line[j + 1..]);
                    return Some((
                        new_line,
                        DiffKind::ValueAnomaly,
                        format!("Metric value anomaly: {}% -> {}%", old_val, new_val),
                    ));
                }
            }
        }
    }
    None
}

fn mutate_status(
    lines: &[String],
    idx: usize,
    _rng: &mut dyn FnMut(u32) -> u32,
) -> Option<(String, DiffKind, String)> {
    let line = &lines[idx];
    let swaps = [
        ("Running", "Pending"),
        ("Running", "CrashLoopBackOff"),
        ("Completed", "Error"),
        ("2/2", "1/2"),
        ("1/1", "0/1"),
    ];
    for &(from, to) in &swaps {
        if line.contains(from) {
            let new_line = line.replacen(from, to, 1);
            return Some((
                new_line,
                DiffKind::StatusChange,
                format!("Status changed: {} -> {}", from, to),
            ));
        }
    }
    // Restart count change
    if let Some(pos) = line.find("   0   ") {
        let new_line = format!("{}   3   {}", &line[..pos], &line[pos + 7..]);
        return Some((
            new_line,
            DiffKind::ValueAnomaly,
            "Restart count changed: 0 -> 3".to_string(),
        ));
    }
    None
}

fn mutate_bar_graph(
    lines: &[String],
    idx: usize,
    rng: &mut dyn FnMut(u32) -> u32,
) -> Option<(String, DiffKind, String)> {
    let line = &lines[idx];
    // Detect bar pattern [████░░░░]
    if !line.contains('█') {
        return None;
    }

    let filled = line.matches('█').count();
    let empty = line.matches('░').count();
    let total = filled + empty;
    if total == 0 {
        return None;
    }

    // Change bar length
    let new_filled = if filled < total / 2 {
        filled + 3 + (rng(4) as usize)
    } else {
        filled.saturating_sub(3 + rng(4) as usize).max(1)
    };
    let new_filled = new_filled.min(total);
    let new_empty = total - new_filled;

    let old_bar = format!("{}{}", "█".repeat(filled), "░".repeat(empty));
    let new_bar = format!("{}{}", "█".repeat(new_filled), "░".repeat(new_empty));

    if line.contains(&old_bar) {
        let new_line = line.replacen(&old_bar, &new_bar, 1);

        let old_pct = (filled as f64 / total as f64 * 100.0) as u32;
        let new_pct = (new_filled as f64 / total as f64 * 100.0) as u32;

        // Also update the percentage number if present
        let old_pct_str = format!("{}%", old_pct);
        let new_pct_str = format!("{}%", new_pct);
        let new_line = if new_line.contains(&old_pct_str) {
            new_line.replacen(&old_pct_str, &new_pct_str, 1)
        } else {
            new_line
        };

        return Some((
            new_line,
            DiffKind::GraphScaleChange,
            format!("Graph bar changed: {}% -> {}%", old_pct, new_pct),
        ));
    }
    None
}

fn mutate_metric_number(
    lines: &[String],
    idx: usize,
    rng: &mut dyn FnMut(u32) -> u32,
) -> Option<(String, DiffKind, String)> {
    let line = &lines[idx];
    let bytes = line.as_bytes();
    let mut num_positions: Vec<(usize, usize)> = Vec::new();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i].is_ascii_digit() {
            let start = i;
            while i < bytes.len() && (bytes[i].is_ascii_digit() || bytes[i] == b'.') {
                i += 1;
            }
            if i - start >= 2 {
                num_positions.push((start, i));
            }
        } else {
            i += 1;
        }
    }

    if num_positions.is_empty() {
        return None;
    }

    let (start, end) = num_positions[rng(num_positions.len() as u32) as usize];
    let old_val = &line[start..end];
    if let Ok(n) = old_val.parse::<i64>() {
        if n < 10 {
            return None;
        }
        let delta = (rng(20) as i64) + 5;
        let new_val = if rng(2) == 0 {
            n + delta
        } else {
            (n - delta).max(0)
        };
        let new_line = format!("{}{}{}", &line[..start], new_val, &line[end..]);
        return Some((
            new_line,
            DiffKind::ValueChange,
            format!("Metric number changed: {} -> {}", old_val, new_val),
        ));
    }
    None
}

fn mutate_metric_anomaly(
    lines: &[String],
    idx: usize,
    rng: &mut dyn FnMut(u32) -> u32,
) -> Option<(String, DiffKind, String)> {
    // Make a value look anomalous (out of normal range)
    mutate_metric_value(lines, idx, rng).map(|(l, _, e)| (l, DiffKind::ValueAnomaly, e))
}

fn mutate_metric_format_equiv(
    lines: &[String],
    idx: usize,
    _rng: &mut dyn FnMut(u32) -> u32,
) -> Option<(String, DiffKind, String)> {
    let line = &lines[idx];
    // Alignment/spacing changes
    if line.contains("  ") {
        let trimmed = line.replace("  ", " ");
        if trimmed != *line {
            // Re-pad to look similar
            return Some((
                trimmed,
                DiffKind::SemanticEquivalent,
                "Column spacing changed (semantic equivalent - NOT a real difference)".to_string(),
            ));
        }
    }
    // Unit format equivalence: MiB vs MB, GiB vs GB
    let equivs = [("MiB", "MB"), ("GiB", "GB")];
    for &(from, to) in &equivs {
        if line.contains(from) {
            let new_line = line.replacen(from, to, 1);
            return Some((
                new_line,
                DiffKind::SemanticEquivalent,
                format!(
                    "Unit format changed: {} -> {} (semantic equivalent - NOT a real difference)",
                    from, to
                ),
            ));
        }
    }
    None
}
