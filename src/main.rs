//! State Toggle: one key, two commands, one state-check command.
//!
//! - State command exit code 0 => "on" (state 1), anything else => "off" (state 0).
//! - Key press: check state, run "off command" if on, else "on command".
//! - Background poller re-runs the state command every `interval` seconds
//!   while the key is visible, so external changes show up on the key.

pub mod actions;
pub mod shell;

use openaction::{OpenActionResult, register_action, run};
use std::env;

#[tokio::main]
async fn main() -> OpenActionResult<()> {
	{
		use simplelog::*;
		if let Err(error) = TermLogger::init(
			LevelFilter::Info,
			Config::default(),
			TerminalMode::Stdout,
			ColorChoice::Never,
		) {
			eprintln!("Logger initialization failed: {error}");
		}
	}

	register_action(actions::toggle::ToggleAction).await;

	run(env::args().collect()).await
}
