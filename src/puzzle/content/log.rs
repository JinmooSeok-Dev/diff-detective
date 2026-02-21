use crate::puzzle::{CompareMode, DiffKind, Difference};
use rand::Rng;

type MutationFn =
    dyn Fn(&[String], usize, &mut dyn FnMut(u32) -> u32) -> Option<(String, DiffKind, String)>;

pub fn get_templates() -> Vec<Vec<&'static str>> {
    vec![
        // Web server access log
        vec![
            "2024-01-15 08:23:01.234 INFO  [http-server] Server started on port 8080",
            "2024-01-15 08:23:01.456 INFO  [http-server] Health check endpoint registered",
            "2024-01-15 08:23:05.789 INFO  [auth] JWT token validator initialized",
            "2024-01-15 08:23:12.001 INFO  [http-server] GET /api/users 200 12ms",
            "2024-01-15 08:23:12.345 INFO  [http-server] GET /api/users/42 200 8ms",
            "2024-01-15 08:23:15.678 INFO  [http-server] POST /api/orders 201 45ms",
            "2024-01-15 08:23:16.012 WARN  [http-server] GET /api/products 200 2150ms (slow)",
            "2024-01-15 08:23:18.234 INFO  [http-server] DELETE /api/cache 204 3ms",
            "2024-01-15 08:23:20.567 ERROR [database] Connection pool exhausted, waiting...",
            "2024-01-15 08:23:21.890 INFO  [database] Connection acquired after 1.3s",
            "2024-01-15 08:23:22.123 INFO  [http-server] GET /api/orders/100 200 15ms",
            "2024-01-15 08:23:25.456 INFO  [http-server] PUT /api/users/42 200 22ms",
            "2024-01-15 08:23:28.789 INFO  [metrics] Request count: 847, Avg latency: 18ms",
        ],
        // Kubernetes pod logs
        vec![
            "2024-03-10 14:00:01 INFO  Starting application v2.3.1",
            "2024-03-10 14:00:02 INFO  Loading configuration from /etc/config/app.yaml",
            "2024-03-10 14:00:02 INFO  Database connection established: postgres://db:5432/myapp",
            "2024-03-10 14:00:03 INFO  Redis connection established: redis://cache:6379",
            "2024-03-10 14:00:03 INFO  Worker pool initialized with 8 threads",
            "2024-03-10 14:00:05 INFO  Listening on 0.0.0.0:8080",
            "2024-03-10 14:00:10 INFO  Readiness probe: OK",
            "2024-03-10 14:00:15 INFO  Liveness probe: OK",
            "2024-03-10 14:01:00 WARN  High memory usage: 78% (limit: 512Mi)",
            "2024-03-10 14:01:30 INFO  GC completed: freed 45MB in 12ms",
            "2024-03-10 14:02:00 INFO  Processed 1250 events in last 60s",
            "2024-03-10 14:02:01 INFO  Queue depth: 23 (backlog: 0)",
            "2024-03-10 14:02:30 WARN  Retry attempt 1/3 for upstream service call",
            "2024-03-10 14:02:31 INFO  Upstream service responded after retry",
        ],
        // Application error log with stack traces
        vec![
            "2024-06-20 09:15:00.001 INFO  [main] Application starting...",
            "2024-06-20 09:15:01.234 INFO  [main] Configuration loaded successfully",
            "2024-06-20 09:15:02.567 INFO  [db] Migrating database schema to v15",
            "2024-06-20 09:15:03.890 INFO  [db] Migration completed in 1.3s",
            "2024-06-20 09:15:05.123 ERROR [api] Unhandled exception in request handler",
            "2024-06-20 09:15:05.124 ERROR [api] java.lang.NullPointerException",
            "2024-06-20 09:15:05.124 ERROR [api]   at com.app.service.UserService.getUser(UserService.java:42)",
            "2024-06-20 09:15:05.124 ERROR [api]   at com.app.controller.UserController.handleGet(UserController.java:28)",
            "2024-06-20 09:15:05.124 ERROR [api]   at com.app.filter.AuthFilter.doFilter(AuthFilter.java:15)",
            "2024-06-20 09:15:06.456 WARN  [api] Circuit breaker opened for payment-service",
            "2024-06-20 09:15:10.789 INFO  [api] Circuit breaker half-open, testing...",
            "2024-06-20 09:15:11.012 INFO  [api] Circuit breaker closed, service recovered",
            "2024-06-20 09:15:15.345 INFO  [metrics] Error rate: 0.3%, P99 latency: 45ms",
        ],
        // CI/CD pipeline log
        vec![
            "[2024-02-28 10:00:00] STEP 1/8: Cloning repository...",
            "[2024-02-28 10:00:05] INFO: Checked out branch: feature/auth-v2",
            "[2024-02-28 10:00:05] INFO: Commit: a1b2c3d \"Add OAuth2 support\"",
            "[2024-02-28 10:00:06] STEP 2/8: Installing dependencies...",
            "[2024-02-28 10:00:30] INFO: Installed 142 packages in 24s",
            "[2024-02-28 10:00:31] STEP 3/8: Running linter...",
            "[2024-02-28 10:00:35] INFO: Linter passed (0 errors, 2 warnings)",
            "[2024-02-28 10:00:36] STEP 4/8: Running unit tests...",
            "[2024-02-28 10:01:15] INFO: 284 tests passed, 0 failed, 3 skipped",
            "[2024-02-28 10:01:16] STEP 5/8: Running integration tests...",
            "[2024-02-28 10:02:00] INFO: 45 tests passed, 0 failed",
            "[2024-02-28 10:02:01] STEP 6/8: Building Docker image...",
            "[2024-02-28 10:02:30] INFO: Image built: app:a1b2c3d (size: 245MB)",
            "[2024-02-28 10:02:31] STEP 7/8: Pushing to registry...",
            "[2024-02-28 10:02:45] INFO: Pushed to registry.example.com/app:a1b2c3d",
            "[2024-02-28 10:02:46] STEP 8/8: Deploying to staging...",
            "[2024-02-28 10:03:00] INFO: Deployment complete. Health check: OK",
        ],
        // Distributed system / microservice log
        vec![
            "2024-08-05 16:30:00.100 INFO  [gateway] Incoming request: POST /api/checkout req_id=abc123",
            "2024-08-05 16:30:00.105 INFO  [gateway] Forwarding to order-service req_id=abc123",
            "2024-08-05 16:30:00.200 INFO  [order-svc] Processing order req_id=abc123 user=U-4521",
            "2024-08-05 16:30:00.250 INFO  [order-svc] Validating inventory for 3 items req_id=abc123",
            "2024-08-05 16:30:00.400 INFO  [inventory-svc] Stock check: item-A=15, item-B=3, item-C=42",
            "2024-08-05 16:30:00.450 INFO  [order-svc] Inventory validated req_id=abc123",
            "2024-08-05 16:30:00.500 INFO  [order-svc] Calling payment-service req_id=abc123 amount=$127.50",
            "2024-08-05 16:30:01.200 INFO  [payment-svc] Payment processed: txn=TXN-98765 status=SUCCESS",
            "2024-08-05 16:30:01.250 INFO  [order-svc] Order confirmed: ORD-54321 req_id=abc123",
            "2024-08-05 16:30:01.300 INFO  [notification-svc] Sending confirmation email to user U-4521",
            "2024-08-05 16:30:01.350 INFO  [gateway] Response: 200 OK req_id=abc123 latency=1250ms",
        ],
    ]
}

pub fn apply_log_mutations(
    lines: &[String],
    num_diffs: usize,
    mode: CompareMode,
    rng: &mut impl Rng,
) -> (Vec<String>, Vec<Difference>) {
    let mut modified = lines.to_vec();
    let mut differences = Vec::new();
    let mut used: std::collections::HashSet<usize> = std::collections::HashSet::new();

    let non_empty: Vec<usize> = lines
        .iter()
        .enumerate()
        .filter(|(_, l)| !l.trim().is_empty())
        .map(|(i, _)| i)
        .collect();

    let strategies: Vec<&MutationFn> = match mode {
        CompareMode::Exact => vec![
            &mutate_severity,
            &mutate_timestamp,
            &mutate_error_code,
            &mutate_log_value,
        ],
        CompareMode::Semantic => vec![
            &mutate_severity,
            &mutate_error_code,
            &mutate_log_value,
            &mutate_log_format_equiv,
        ],
    };

    let mut attempts = 0;
    while differences.len() < num_diffs && attempts < num_diffs * 15 {
        attempts += 1;
        let idx = non_empty[rng.gen_range(0..non_empty.len())];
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

fn mutate_severity(
    lines: &[String],
    idx: usize,
    _rng: &mut dyn FnMut(u32) -> u32,
) -> Option<(String, DiffKind, String)> {
    let line = &lines[idx];
    let swaps = [
        ("INFO ", "WARN "),
        ("WARN ", "INFO "),
        ("INFO ", "ERROR"),
        ("ERROR", "WARN "),
        ("WARN ", "ERROR"),
        ("INFO:", "WARN:"),
    ];
    for &(from, to) in &swaps {
        if line.contains(from) {
            let new_line = line.replacen(from, to, 1);
            return Some((
                new_line,
                DiffKind::SeverityChange,
                format!("Log severity changed: {} -> {}", from.trim(), to.trim()),
            ));
        }
    }
    None
}

fn mutate_timestamp(
    lines: &[String],
    idx: usize,
    rng: &mut dyn FnMut(u32) -> u32,
) -> Option<(String, DiffKind, String)> {
    let line = &lines[idx];
    // Find HH:MM:SS pattern
    let bytes = line.as_bytes();
    for i in 0..bytes.len().saturating_sub(7) {
        if bytes[i].is_ascii_digit()
            && bytes[i + 1].is_ascii_digit()
            && bytes[i + 2] == b':'
            && bytes[i + 3].is_ascii_digit()
            && bytes[i + 4].is_ascii_digit()
            && bytes[i + 5] == b':'
            && bytes[i + 6].is_ascii_digit()
            && bytes[i + 7].is_ascii_digit()
        {
            let old_sec = &line[i + 6..i + 8];
            if let Ok(s) = old_sec.parse::<u32>() {
                let new_s = (s + 1 + rng(5)) % 60;
                let new_line = format!("{}{:02}{}", &line[..i + 6], new_s, &line[i + 8..]);
                return Some((
                    new_line,
                    DiffKind::TimestampChange,
                    format!("Timestamp seconds changed: {} -> {:02}", old_sec, new_s),
                ));
            }
        }
    }
    None
}

fn mutate_error_code(
    lines: &[String],
    idx: usize,
    _rng: &mut dyn FnMut(u32) -> u32,
) -> Option<(String, DiffKind, String)> {
    let line = &lines[idx];
    // HTTP status codes
    let codes = [
        ("200", "201"),
        ("201", "200"),
        ("200", "404"),
        ("204", "200"),
        ("200", "500"),
    ];
    for &(from, to) in &codes {
        if line.contains(from) {
            let new_line = line.replacen(from, to, 1);
            return Some((
                new_line,
                DiffKind::ErrorCodeChange,
                format!("Status/error code changed: {} -> {}", from, to),
            ));
        }
    }
    // Port numbers / counts
    let num_patterns = [
        ("8080", "8081"),
        ("5432", "5433"),
        ("6379", "6380"),
        ("512Mi", "256Mi"),
        ("1250ms", "250ms"),
    ];
    for &(from, to) in &num_patterns {
        if line.contains(from) {
            let new_line = line.replacen(from, to, 1);
            return Some((
                new_line,
                DiffKind::ValueChange,
                format!("Value changed: {} -> {}", from, to),
            ));
        }
    }
    None
}

fn mutate_log_value(
    lines: &[String],
    idx: usize,
    rng: &mut dyn FnMut(u32) -> u32,
) -> Option<(String, DiffKind, String)> {
    let line = &lines[idx];
    // Find standalone numbers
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
        let delta = (rng(10) as i64) + 1;
        let new_val = if rng(2) == 0 {
            n + delta
        } else {
            (n - delta).max(0)
        };
        let new_line = format!("{}{}{}", &line[..start], new_val, &line[end..]);
        return Some((
            new_line,
            DiffKind::ValueChange,
            format!("Numeric value changed: {} -> {}", old_val, new_val),
        ));
    }
    None
}

fn mutate_log_format_equiv(
    lines: &[String],
    idx: usize,
    _rng: &mut dyn FnMut(u32) -> u32,
) -> Option<(String, DiffKind, String)> {
    let line = &lines[idx];
    // Formatting changes that don't affect meaning
    let equivs = [
        ("  [", " ["),       // double space -> single
        ("INFO ", "INFO  "), // extra space in level
        (": ", " - "),       // colon vs dash separator
    ];
    for &(from, to) in &equivs {
        if line.contains(from) {
            let new_line = line.replacen(from, to, 1);
            return Some((
                new_line,
                DiffKind::SemanticEquivalent,
                "Log format changed (semantic equivalent - NOT a real difference)".to_string(),
            ));
        }
    }
    None
}
