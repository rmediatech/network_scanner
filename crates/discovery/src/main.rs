mod cli;

use clap::Parser;

fn main() {
    let timer = sovereign_telemetry::ExecutionTimer::start();
    let args = cli::Args::parse();
    let res = cli::run(args);
    if let Ok(sst) = sovereign_telemetry::TelemetryEngine::open("network_scanner_telemetry.db", None, 256) {
        let (sev, code) = if res.is_ok() {
            (sovereign_telemetry::Severity::Info, Some(0))
        } else {
            (sovereign_telemetry::Severity::Error, Some(1))
        };
        let ev = sovereign_telemetry::TelemetryEvent::new(
            "network_scanner",
            "discovery.cli",
            "local",
            "discovery-cli",
            "exec",
            "network_scanner cli",
            sev,
            sovereign_telemetry::RetentionTier::Ephemeral,
        )
        .with_timing(code, timer.elapsed_nanos());
        sst.record(ev);
    }
    if let Err(e) = res {
        eprintln!("{}", e);
        std::process::exit(1);
    }
}
