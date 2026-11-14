//! Imperative shell: argument parsing, serialization and bounded file publication.
use fabric_lab::{compare, fixture, ArmResult, ArtifactKey, Fault, Request, Scenario, Totals};
use std::fmt::Write as FmtWrite;
use std::{
    env,
    fs::{self, OpenOptions},
    io::Write,
    path::{Path, PathBuf},
    process::ExitCode,
};

const HELP: &str = "Fabric Lab synthetic artifact exchange\n\nUsage:\n  fabric-lab benchmark --out NEW_DIRECTORY\n  fabric-lab --help\n\nParent must exist; output directory must be new.\nWrites inputs.json, results.json, summary.md, then empty COMPLETE.\nLogical ticks and tiny authored bytes only; no real network or runtime.\n";
enum Command {
    Help,
    Benchmark(PathBuf),
}
fn parse(args: &[String]) -> Result<Command, String> {
    match args {
        [flag] if flag == "--help" || flag == "-h" => Ok(Command::Help),
        [command, flag, path]
            if command == "benchmark"
                && flag == "--out"
                && !path.is_empty()
                && !path.starts_with('-') =>
        {
            Ok(Command::Benchmark(PathBuf::from(path)))
        }
        _ => Err("expected `benchmark --out NEW_DIRECTORY` or `--help`".into()),
    }
}
fn main() -> ExitCode {
    let args: Vec<_> = env::args().skip(1).collect();
    match parse(&args) {
        Ok(Command::Help) => {
            print!("{HELP}");
            ExitCode::SUCCESS
        }
        Ok(Command::Benchmark(path)) => match benchmark(&path) {
            Ok(summary) => {
                print!("{summary}");
                ExitCode::SUCCESS
            }
            Err(error) => {
                eprintln!("fabric-lab: {error}");
                ExitCode::FAILURE
            }
        },
        Err(error) => {
            eprintln!("{error}\n\n{HELP}");
            ExitCode::from(2)
        }
    }
}
fn benchmark(path: &Path) -> Result<String, String> {
    let scenario = fixture::shared_link();
    let results = compare(&scenario)?;
    let inputs = input_json(&scenario);
    let report = report_json(&scenario, &results);
    let summary = summary_markdown(&results);
    fs::create_dir(path)
        .map_err(|e| format!("cannot create new output directory {}: {e}", path.display()))?;
    for (name, content) in [
        ("inputs.json", inputs.as_str()),
        ("results.json", report.as_str()),
        ("summary.md", summary.as_str()),
    ] {
        let mut file = OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(path.join(name))
            .map_err(|e| format!("incomplete output: {e}"))?;
        file.write_all(content.as_bytes())
            .map_err(|e| format!("incomplete output: {e}"))?;
    }
    OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(path.join("COMPLETE"))
        .map_err(|e| format!("incomplete output: {e}"))?;
    Ok(summary)
}
fn q(value: &str) -> String {
    let mut result = String::from("\"");
    for ch in value.chars() {
        match ch {
            '"' => result.push_str("\\\""),
            '\\' => result.push_str("\\\\"),
            '\n' => result.push_str("\\n"),
            '\r' => result.push_str("\\r"),
            '\t' => result.push_str("\\t"),
            ch if ch <= '\u{1f}' => {
                write!(result, "\\u{:04x}", ch as u32).expect("String write");
            }
            ch => result.push(ch),
        }
    }
    result.push('"');
    result
}
fn opt(value: Option<u64>) -> String {
    value.map_or_else(|| "null".into(), |n| n.to_string())
}
fn key_json(key: &ArtifactKey) -> String {
    format!(
        "{{\"name\":{},\"generation\":{}}}",
        q(&key.name),
        key.generation
    )
}
fn bytes_json(bytes: &[u8]) -> String {
    format!(
        "[{}]",
        bytes
            .iter()
            .map(u8::to_string)
            .collect::<Vec<_>>()
            .join(",")
    )
}
fn request_json(r: &Request) -> String {
    let cutoff = match r.fault {
        Fault::Interrupt { after_bytes } => after_bytes.to_string(),
        _ => "null".into(),
    };
    format!("{{\"id\":{},\"source\":{},\"destination\":{},\"artifact\":{},\"arrival_tick\":{},\"cache_allowed\":{},\"fault\":{},\"interrupt_after_bytes\":{}}}",q(&r.id),q(&r.source),q(&r.destination),key_json(&r.artifact),r.arrival_tick,r.cache_allowed,q(r.fault.name()),cutoff)
}
fn input_json(s: &Scenario) -> String {
    let artifacts = s
        .artifacts
        .iter()
        .map(|a| {
            format!(
                "{{\"artifact\":{},\"expected_payload\":{}}}",
                key_json(&a.key),
                bytes_json(&a.payload)
            )
        })
        .collect::<Vec<_>>()
        .join(",\n");
    let requests = s
        .requests
        .iter()
        .map(request_json)
        .collect::<Vec<_>>()
        .join(",\n");
    let cache = s
        .initial_cache
        .iter()
        .map(|c| {
            format!(
                "{{\"destination\":{},\"artifact\":{},\"payload\":{}}}",
                q(&c.destination),
                key_json(&c.artifact),
                bytes_json(&c.payload)
            )
        })
        .collect::<Vec<_>>()
        .join(",\n");
    format!("{{\"schema\":\"fabric-lab.inputs.v1\",\"scenario_id\":{},\"link_bytes_per_tick\":{},\"queue_capacity\":{},\"horizon_ticks\":{},\"artifacts\":[{}],\"requests\":[{}],\"initial_cache\":[{}]}}\n",q(&s.id),s.link_bytes_per_tick,s.queue_capacity,s.horizon_ticks,artifacts,requests,cache)
}
fn totals_json(t: &Totals) -> String {
    format!("{{\"planned\":{},\"validated\":{},\"failed\":{},\"unfinished_pending\":{},\"unfinished_queued\":{},\"unfinished_running\":{},\"remote_attempts\":{},\"requested_bytes\":{},\"attempted_link_payload_bytes\":{},\"link_bytes\":{},\"validated_bytes\":{},\"local_bytes\":{},\"cache_bytes\":{},\"invalid_cache_entries\":{},\"latency_sum_ticks\":{}}}",t.planned,t.validated,t.failed,t.unfinished_pending,t.unfinished_queued,t.unfinished_running,t.remote_attempts,t.requested_bytes,t.attempted_link_payload_bytes,t.link_bytes,t.validated_bytes,t.local_bytes,t.cache_bytes,t.invalid_cache_entries,t.latency_sum_ticks)
}
fn report_json(s: &Scenario, results: &[ArmResult]) -> String {
    let arms=results.iter().map(|arm|{
        let rows=arm.requests.iter().map(|r|format!("{{\"request\":{},\"requested_bytes\":{},\"status\":{},\"path\":{},\"admitted_tick\":{},\"started_tick\":{},\"finished_tick\":{},\"link_bytes\":{},\"validated_bytes\":{},\"invalid_cache_entries\":{}}}",request_json(&r.request),r.requested_bytes,q(r.status.name()),r.path.map_or_else(||"null".into(),|p|q(p.name())),opt(r.admitted_tick),opt(r.started_tick),opt(r.finished_tick),r.link_bytes,r.validated_bytes,r.invalid_cache_entries)).collect::<Vec<_>>().join(",\n");
        format!("{{\"policy\":{},\"observation_end_tick\":{},\"all_validated_makespan_ticks\":{},\"peak_queue\":{},\"peak_active\":{},\"peak_link_bytes_per_tick\":{},\"totals\":{},\"requests\":[{}]}}",q(arm.policy.name()),arm.observation_end_tick,opt(arm.all_validated_makespan_ticks),arm.peak_queue,arm.peak_active,arm.peak_link_bytes_per_tick,totals_json(&arm.totals),rows)
    }).collect::<Vec<_>>().join(",\n");
    format!("{{\"schema\":\"fabric-lab.report.v1\",\"scenario_id\":{},\"package_version\":{},\"source_revision\":null,\"source_revision_status\":\"not_recorded\",\"measurement_scope\":\"authored logical bytes and ticks; no real network or physical performance measurement\",\"integrity_check\":\"exact byte equality against authored expected payload, not a cryptographic protocol\",\"arms\":[{}]}}\n",q(&s.id),q(env!("CARGO_PKG_VERSION")),arms)
}
fn summary_markdown(results: &[ArmResult]) -> String {
    let mut text=String::from("# Fabric Lab synthetic shared-link report\n\nAll durations are logical ticks and bytes are tiny authored payloads.\n\n| Policy | Validated/planned | Failed | Unfinished | Remote attempts | Link bytes | Validated bytes | Observation end (ticks) | All-validated makespan |\n| --- | --- | --- | --- | --- | --- | --- | --- | --- |\n");
    for r in results {
        let t = &r.totals;
        writeln!(
            text,
            "| {} | {}/{} | {} | {} | {} | {} | {} | {} | {} |",
            r.policy.name(),
            t.validated,
            t.planned,
            t.failed,
            t.unfinished_pending + t.unfinished_queued + t.unfinished_running,
            t.remote_attempts,
            t.link_bytes,
            t.validated_bytes,
            r.observation_end_tick,
            opt(r.all_validated_makespan_ticks)
        )
        .expect("String write");
    }
    text.push_str("\nThe full input and every request remain in inputs.json/results.json, including failed and unfinished requests. Observation end is the all-terminal boundary or horizon; it does not imply all requests validated. All-validated makespan is absent if any request failed or remains unfinished.\n\nLink bytes include corrupt, truncated and interrupted traffic; validated bytes count only exact matches. Requested bytes cover all planned requests. Attempted link payload bytes count the full expected size of every started remote request, even if only a prefix moves. Local/cache bytes are validated logical reuse and consume zero modeled link time. End-to-end latency sums include validated requests only and must be read with their count/planned count.\n\nBoth policies share the same FIFO dispatcher, local availability, request-bound faults and limits. The cache arm rechecks exact name/generation/destination and payload equality. Fault-bearing requests are explicitly non-cacheable and remote in both arms, so cache hits cannot hide fault exposure. Cache entries have no eviction or expiration in this bounded seed; old generations are separate identities.\n\nNo real node, NIC, GPU, network stack, transfer owner, cryptographic hash, storage durability or zero-copy mechanism was executed. This simulation does not establish physical throughput, heterogeneous hardware capability, production security or replay. No retries/resumption are modeled. Source revision is explicitly unrecorded; suite/package labels are not content hashes. Presence of the empty COMPLETE marker means artifact publication finished, not all requests succeeded.\n");
    text
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn strings_escape_controls_and_arguments_are_strict() {
        assert_eq!(q("\"\\\n\u{0000}é"), "\"\\\"\\\\\\n\\u0000é\"");
        for args in [
            vec!["benchmark", "--out", "x", "extra"],
            vec!["benchmark", "--out", "--bad"],
        ] {
            assert!(parse(&args.into_iter().map(String::from).collect::<Vec<_>>()).is_err());
        }
    }
}
