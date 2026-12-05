<p align="center">
  <img src="plugin/com.tisinen.statetoggle.sdPlugin/icons/plugin.svg" width="150" alt="State Toggle logo"/>
</p>

# State Toggle

An OpenDeck plugin that turns one key into an on/off switch for anything you can control from a shell. Give it
an on command, an off command and a command that checks the current state, and the key runs the right one and
shows whether the thing is on or off.

## Features

- One key, two commands: pressing it runs _Off command_ when the state is on, _On command_ when it's off
- A state command decides what "on" means, based on its exit code
- Polls the state in the background, so changes made outside OpenDeck show up on the key
- Works without a state command too, as a plain two-state toggle
- Shows an alert on the key when a command fails
- Runs commands on the host even when OpenDeck is sandboxed in Flatpak or Distrobox

---

## Requirements

| Platform        | Status               |
| --------------- | -------------------- |
| Linux           | Tested with OpenDeck |
| Windows / macOS | Not supported        |

## Installation

<details>
<summary><strong>From a release file</strong></summary>

1. Download `com.tisinen.statetoggle.sdPlugin` from the [Releases](../../releases/latest) page.
2. In OpenDeck, go to `Plugins` → `Install From File` and pick the downloaded file.

</details>

<details>
<summary><strong>From source</strong></summary>

Build the plugin as described in [Building](#building), then either:

| Method           | Steps                                                                                                      |
| ---------------- | ---------------------------------------------------------------------------------------------------------- |
| Install directly | `./build.sh --install`, then restart OpenDeck                                                              |
| From a package   | `./build.sh`, then in OpenDeck `Plugins` → `Install From File` and pick `com.tisinen.statetoggle.sdPlugin` |

</details>

---

## Actions

| Action       | What it does                                                                    |
| ------------ | ------------------------------------------------------------------------------- |
| State Toggle | Runs one of two commands depending on a state command, and shows the live state |

### How a press works

1. The state command runs. Exit code `0` means **on**, anything else means **off**.
2. If it's on, _Off command_ runs. If it's off, _On command_ runs.
3. The state command runs again and the key is updated to match.

If the on/off command exits with an error, the key shows an alert. Presses are ignored while a previous press is
still running, so a slow command can't be started twice.

### Without a state command

Leave the state command empty and the key works as a plain toggle. It flips to the other state whenever the
command succeeds, and there's no polling. If the state command fails to run or takes longer than 15 seconds, the
key falls back to the same behaviour for that press.

### What the key shows

| State | Means                                                |
| ----- | ---------------------------------------------------- |
| Off   | State command exited non-zero (or the toggle is off) |
| On    | State command exited with `0` (or the toggle is on)  |

State Toggle can't be used inside Multi Actions.

---

## Settings

Open the property inspector on any State Toggle key. Text fields save when you leave the field or press Enter.

### Commands

| Setting       | Description                                                           |
| ------------- | --------------------------------------------------------------------- |
| On command    | Runs when the key is pressed while the state is off                   |
| Off command   | Runs when the key is pressed while the state is on                    |
| State command | Exits `0` when on, non-zero when off. Leave empty for a plain toggle. |

Commands run with `sh -c` from your home directory, so pipes, `&&` and the like work as usual.

### Polling

| Setting      | Description                                                                         |
| ------------ | ----------------------------------------------------------------------------------- |
| Interval (s) | How often the state command re-runs while the key is visible. Minimum 1, default 5. |

---

## Examples

| Use                  | On command                                 | Off command                                | State command                                                        |
| -------------------- | ------------------------------------------ | ------------------------------------------ | -------------------------------------------------------------------- |
| systemd user service | `systemctl --user start myservice`         | `systemctl --user stop myservice`          | `systemctl --user is-active --quiet myservice`                       |
| libvirt VM           | `virsh -c qemu:///system start myvm`       | `virsh -c qemu:///system shutdown myvm`    | `virsh -c qemu:///system domstate myvm \| grep -qx running`          |
| Mute default mic     | `pactl set-source-mute @DEFAULT_SOURCE@ 1` | `pactl set-source-mute @DEFAULT_SOURCE@ 0` | `pactl get-source-mute @DEFAULT_SOURCE@ \| grep -q yes`              |
| Docker container     | `docker start mycontainer`                 | `docker stop mycontainer`                  | `[ "$(docker inspect -f '{{.State.Running}}' mycontainer)" = true ]` |

---

## Building from Source

Want to build it yourself? You'll need Rust (1.88 or newer), Node.js and `zip`. Then:

```bash
./build.sh --install   # build and install into OpenDeck, restart it afterwards
./build.sh --package   # build a .sdPlugin file in the project root (the default)
```

`--package` builds against the lockfiles, so run `cargo generate-lockfile` once if there's no `Cargo.lock` yet.
Set `OPENDECK_PLUGINS_DIR` to install somewhere other than OpenDeck's default plugins folder.

The project layout:

| Path                                       | Contents                                                                          |
| ------------------------------------------ | --------------------------------------------------------------------------------- |
| `src/`                                     | The plugin binary (Rust, using [openaction](https://crates.io/crates/openaction)) |
| `web/`                                     | The property inspector (Vue 3 + Vite), built into a single `plugin.html`          |
| `plugin/com.tisinen.statetoggle.sdPlugin/` | Manifest, icons and the built property inspector                                  |

## AI Disclosure

This project was developed with the help of AI coding assistants (Claude by Anthropic), which were used to
write and restructure parts of the code and documentation.

## License

See [LICENSE](./LICENSE).
