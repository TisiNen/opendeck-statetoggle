use std::collections::HashMap;
use std::sync::atomic::{AtomicU8, Ordering::Relaxed};
use std::sync::{Arc, LazyLock};
use std::time::Duration;

use openaction::*;
use serde::{Deserialize, Serialize};
use tokio::sync::{Mutex, Notify, RwLock};
use tokio::task::JoinHandle;

use crate::shell::{check_state, run_action};

const STATE_OFF: u16 = 0;
const STATE_ON: u16 = 1;
const UNKNOWN: u8 = u8::MAX;

#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(default)]
pub struct ToggleSettings {
	/// Runs when the key is pressed while the state is off
	on_command: String,
	/// Runs when the key is pressed while the state is on
	off_command: String,
	/// Exit code 0 => on, non-zero => off. Empty => plain toggle, no polling.
	state_command: String,
	/// Poll interval in seconds
	interval: u64,
}

impl Default for ToggleSettings {
	fn default() -> Self {
		Self {
			on_command: String::new(),
			off_command: String::new(),
			state_command: String::new(),
			interval: 5,
		}
	}
}

/// Per-instance runtime data
struct Tracked {
	settings: Arc<RwLock<ToggleSettings>>,
	/// Held while a key press is being processed, so presses and polls don't overlap
	busy: Arc<Mutex<()>>,
	/// Wakes the poller early (settings changed, key press finished)
	wake: Arc<Notify>,
	/// Last state sent to OpenDeck (STATE_OFF / STATE_ON / UNKNOWN).
	/// `Instance::current_state_index` isn't updated by `set_state`, so track it here.
	shown: Arc<AtomicU8>,
	poller: Option<JoinHandle<()>>,
}

impl Tracked {
	fn new(settings: ToggleSettings) -> Self {
		Self {
			settings: Arc::new(RwLock::new(settings)),
			busy: Arc::new(Mutex::new(())),
			wake: Arc::new(Notify::new()),
			shown: Arc::new(AtomicU8::new(UNKNOWN)),
			poller: None,
		}
	}
}

static TRACKED: LazyLock<Mutex<HashMap<InstanceId, Tracked>>> = LazyLock::new(|| Mutex::new(HashMap::new()));

/// Push state to the key if it differs from what's shown
async fn show_state(id: &InstanceId, shown: &AtomicU8, on: bool) {
	let target = if on { STATE_ON } else { STATE_OFF };
	if shown.load(Relaxed) == target as u8 {
		return;
	}
	if let Some(instance) = get_instance(id.clone()).await {
		match instance.set_state(target).await {
			Ok(()) => shown.store(target as u8, Relaxed),
			Err(error) => log::warn!("Failed to set state: {error}"),
		}
	}
}

fn spawn_poller(id: InstanceId, tracked: &Tracked) -> JoinHandle<()> {
	let settings = tracked.settings.clone();
	let busy = tracked.busy.clone();
	let wake = tracked.wake.clone();
	let shown = tracked.shown.clone();
	tokio::spawn(async move {
		loop {
			let current = settings.read().await.clone();
			// Skip while a key press is in progress; it refreshes the state itself
			if let Ok(_guard) = busy.try_lock()
				&& let Some(on) = check_state(&current.state_command).await
			{
				show_state(&id, &shown, on).await;
			}
			tokio::select! {
				_ = tokio::time::sleep(Duration::from_secs(current.interval.max(1))) => {}
				_ = wake.notified() => {}
			}
		}
	})
}

pub struct ToggleAction;

#[async_trait]
impl Action for ToggleAction {
	const UUID: ActionUuid = "com.tisinen.statetoggle.toggle";
	type Settings = ToggleSettings;

	async fn will_appear(&self, instance: &Instance, settings: &Self::Settings) -> OpenActionResult<()> {
		let id = instance.instance_id.clone();
		let mut tracked = Tracked::new(settings.clone());
		tracked.shown.store(instance.current_state_index.load(Relaxed) as u8, Relaxed);
		if !instance.is_in_multi_action {
			tracked.poller = Some(spawn_poller(id.clone(), &tracked));
		}
		if let Some(old) = TRACKED.lock().await.insert(id, tracked)
			&& let Some(handle) = old.poller
		{
			handle.abort();
		}
		Ok(())
	}

	async fn will_disappear(&self, instance: &Instance, _settings: &Self::Settings) -> OpenActionResult<()> {
		if let Some(old) = TRACKED.lock().await.remove(&instance.instance_id)
			&& let Some(handle) = old.poller
		{
			handle.abort();
		}
		Ok(())
	}

	async fn did_receive_settings(&self, instance: &Instance, settings: &Self::Settings) -> OpenActionResult<()> {
		if let Some(tracked) = TRACKED.lock().await.get(&instance.instance_id) {
			*tracked.settings.write().await = settings.clone();
			tracked.wake.notify_one();
		}
		Ok(())
	}

	async fn key_down(&self, instance: &Instance, settings: &Self::Settings) -> OpenActionResult<()> {
		let id = instance.instance_id.clone();
		let settings = settings.clone();

		let (busy, wake, shown) = {
			let mut map = TRACKED.lock().await;
			let tracked = map.entry(id.clone()).or_insert_with(|| {
				let t = Tracked::new(settings.clone());
				t.shown.store(instance.current_state_index.load(Relaxed) as u8, Relaxed);
				t
			});
			(tracked.busy.clone(), tracked.wake.clone(), tracked.shown.clone())
		};

		// Run in background so slow commands don't block the event loop
		tokio::spawn(async move {
			let Ok(_guard) = busy.try_lock() else {
				log::info!("Ignoring key press: previous command still running");
				return;
			};

			let was_on = match check_state(&settings.state_command).await {
				Some(on) => on,
				// No state command (or it failed): fall back to what the key shows
				None => shown.load(Relaxed) == STATE_ON as u8,
			};
			let cmd = if was_on { &settings.off_command } else { &settings.on_command };
			log::info!("State is {}, running: {cmd}", if was_on { "on" } else { "off" });

			let result = run_action(cmd).await;
			if result == Some(false)
				&& let Some(instance) = get_instance(id.clone()).await
			{
				let _ = instance.show_alert().await;
			}

			let now_on = match check_state(&settings.state_command).await {
				Some(on) => on,
				None => match result {
					Some(true) => !was_on,
					_ => was_on,
				},
			};
			show_state(&id, &shown, now_on).await;
			wake.notify_one();
		});

		Ok(())
	}
}
