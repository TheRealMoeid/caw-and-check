//! Native benchmark runner for the baseline engine.
//!
//! This binary is a development/calibration tool. It is not part of the
//! browser application and does not ship in the worker bundle.

use std::process::ExitCode;
use std::time::Instant;

use caw_and_check_core::position::Position;
use caw_and_check_engine::{Engine, NeverCancel, SystemClock};
use caw_and_check_engine_protocol::{ProfileId, Score, SearchLimits, SearchOutcome, SearchRequest};

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("{message}");
            ExitCode::from(2)
        }
    }
}

#[derive(Debug)]
struct BenchConfig {
    depth: u8,
    soft_ms: u64,
    hard_ms: u64,
    nodes: u64,
    profile: String,
    repeats: u32,
}

impl Default for BenchConfig {
    fn default() -> Self {
        Self {
            depth: 6,
            soft_ms: 60_000,
            hard_ms: 120_000,
            nodes: 10_000_000,
            profile: "preview-baseline".to_string(),
            repeats: 1,
        }
    }
}

const POSITIONS: [(&str, &str); 6] = [
    (
        "startpos",
        "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1",
    ),
    (
        "kiwipete",
        "r3k2r/p1ppqpb1/bn2pnp1/3PN3/1p2P3/2N2Q1p/PPPBBPPP/R3K2R w KQkq - 0 1",
    ),
    (
        "scholars-mate-in-1",
        "r1bqkb1r/pppp1ppp/2n2n2/4p2Q/2B1P3/8/PPPP1PPP/RNB1K1NR w KQkq - 4 4",
    ),
    (
        "middlegame",
        "r2q1rk1/ppp2ppp/2npbn2/4p3/4P3/2NPBN2/PPP2PPP/R2Q1RK1 w - - 4 9",
    ),
    ("pawn-endgame", "8/5pk1/6p1/8/3K4/5P2/6P1/8 w - - 0 1"),
    ("queen-endgame", "8/8/8/4k3/8/8/8/3QK3 w - - 0 1"),
];

fn parse_args() -> Result<BenchConfig, String> {
    let mut config = BenchConfig::default();
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        let mut value = |name: &str| -> Result<String, String> {
            args.next()
                .ok_or_else(|| format!("missing value for {name}"))
        };
        match arg.as_str() {
            "--depth" => {
                config.depth = value("--depth")?
                    .parse()
                    .map_err(|_| "--depth must be an integer".to_string())?;
            }
            "--soft" => {
                config.soft_ms = value("--soft")?
                    .parse()
                    .map_err(|_| "--soft must be an integer".to_string())?;
            }
            "--hard" => {
                config.hard_ms = value("--hard")?
                    .parse()
                    .map_err(|_| "--hard must be an integer".to_string())?;
            }
            "--nodes" => {
                config.nodes = value("--nodes")?
                    .parse()
                    .map_err(|_| "--nodes must be an integer".to_string())?;
            }
            "--profile" => {
                config.profile = value("--profile")?;
            }
            "--repeats" => {
                config.repeats = value("--repeats")?
                    .parse()
                    .map_err(|_| "--repeats must be an integer".to_string())?;
            }
            "--help" | "-h" => {
                println!(
                    "Usage: engine-bench [--depth N] [--soft MS] [--hard MS] [--nodes N] \
                     [--profile ID] [--repeats R]"
                );
                std::process::exit(0);
            }
            other => return Err(format!("unknown argument: {other}")),
        }
    }
    Ok(config)
}

fn run() -> Result<(), String> {
    let config = parse_args()?;
    let profile_id = ProfileId::new(config.profile.clone()).map_err(|error| error.to_string())?;
    let mut engine = Engine::new();
    println!(
        "profile={} requested_depth={} soft_ms={} hard_ms={} nodes={} table_bytes={}",
        profile_id,
        config.depth,
        config.soft_ms,
        config.hard_ms,
        config.nodes,
        engine.table_size_bytes()
    );
    for repeat in 0..config.repeats {
        for (name, fen) in POSITIONS {
            let position = Position::from_fen(fen).map_err(|error| error.to_string())?;
            let limits = SearchLimits::new(
                Some(config.depth),
                Some(config.nodes),
                Some(config.soft_ms),
                Some(config.hard_ms),
            );
            let request = SearchRequest::new(
                u64::from(repeat) + 1,
                1,
                1,
                0,
                fen,
                vec![position.position_key()],
                profile_id.clone(),
                limits,
                None,
            );
            let clock = SystemClock::new();
            let wall_start = Instant::now();
            let response = engine.search(&request, &clock, &NeverCancel);
            let wall_ms = wall_start.elapsed().as_millis() as u64;
            match response.outcome {
                SearchOutcome::Search { result } => {
                    let best = result
                        .best_move
                        .map(|mv| {
                            format!(
                                "{}{}{}",
                                mv.from,
                                mv.to,
                                mv.promotion
                                    .map(|promotion| format!("={promotion:?}"))
                                    .unwrap_or_default()
                            )
                        })
                        .unwrap_or_else(|| "-".to_string());
                    let score = result
                        .score
                        .map(|score| match score {
                            Score::Centipawns { cp } => format!("{cp}cp"),
                            Score::Mate { moves } => format!("mate {moves}"),
                        })
                        .unwrap_or_else(|| "-".to_string());
                    let nodes = result.diagnostics.nodes;
                    let elapsed = result.diagnostics.elapsed_ms.max(1);
                    let nps = nodes.saturating_mul(1000) / elapsed;
                    let pv = result
                        .diagnostics
                        .principal_variation
                        .iter()
                        .map(|mv| format!("{}{}", mv.from, mv.to))
                        .collect::<Vec<_>>()
                        .join(" ");
                    println!(
                        "{name}: stop={:?} depth={}/{} score={} best={} nodes={} elapsed_ms={} wall_ms={} nps={} pv=[{}]",
                        result.stop_reason,
                        result.diagnostics.completed_depth,
                        config.depth,
                        score,
                        best,
                        nodes,
                        result.diagnostics.elapsed_ms,
                        wall_ms,
                        nps,
                        pv
                    );
                }
                SearchOutcome::Error { error } => {
                    return Err(format!(
                        "{name}: engine error {:?}: {}",
                        error.code, error.message
                    ));
                }
            }
        }
    }
    Ok(())
}
