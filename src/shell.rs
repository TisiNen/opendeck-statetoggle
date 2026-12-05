//! Running user-supplied shell commands, escaping Flatpak/Distrobox sandboxes.

use std::process::Stdio;
use std::time::Duration;

use tokio::process::Command;

const STATE_CHECK_TIMEOUT: Duration = Duration::from_secs(15);

#[cfg(unix)]
fn is_flatpak() -> bool {
	std::env::var("FLATPAK_ID").is_ok()
		|| std::env::var("container")
			.map(|x| x.to_lowercase().trim() == "flatpak")
			.unwrap_or(false)
}

#[cfg(unix)]
fn is_distrobox() -> bool {
	std::env::var("CONTAINER_ID").is_ok()
}

/// Build a shell command, escaping Flatpak/Distrobox sandboxes the same way the starter pack does
fn shell(cmd: &str) -> Command {
	#[cfg(unix)]
	let mut command = if is_flatpak() {
		let mut c = Command::new("flatpak-spawn");
		c.args(["--host", "sh", "-c", cmd]);
		c
	} else if is_distrobox() && !cmd.trim_start().starts_with("distrobox-host-exec") {
		let mut c = Command::new("distrobox-host-exec");
		c.args(["sh", "-c", cmd]);
		c
	} else {
		let mut c = Command::new("sh");
		c.args(["-c", cmd]);
		c
	};
	#[cfg(windows)]
	let mut command = {
		let mut c = Command::new("cmd");
		c.raw_arg(format!("/C {cmd}"));
		c
	};
	command.stdin(Stdio::null()).kill_on_drop(true);
	if let Some(home) = std::env::home_dir() {
		command.current_dir(home);
	}
	command
}

/// Run the state command. `None` if empty or it failed to run / timed out.
pub async fn check_state(cmd: &str) -> Option<bool> {
	if cmd.trim().is_empty() {
		return None;
	}
	let mut command = shell(cmd);
	command.stdout(Stdio::null()).stderr(Stdio::null());
	match tokio::time::timeout(STATE_CHECK_TIMEOUT, command.status()).await {
		Ok(Ok(status)) => Some(status.success()),
		Ok(Err(error)) => {
			log::warn!("State command failed to start: {error}");
			None
		}
		Err(_) => {
			log::warn!("State command timed out after {STATE_CHECK_TIMEOUT:?}");
			None
		}
	}
}

/// Run an on/off command. `None` if empty, else whether it exited successfully.
pub async fn run_action(cmd: &str) -> Option<bool> {
	if cmd.trim().is_empty() {
		return None;
	}
	match shell(cmd).output().await {
		Ok(output) => {
			if !output.status.success() {
				log::warn!(
					"Command `{cmd}` exited with {}: {}",
					output.status,
					String::from_utf8_lossy(&output.stderr).trim()
				);
			}
			Some(output.status.success())
		}
		Err(error) => {
			log::warn!("Command `{cmd}` failed to start: {error}");
			Some(false)
		}
	}
}
