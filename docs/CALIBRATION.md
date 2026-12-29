# Calibration protocol

M0 records how CPU and GPU temperatures respond to changes in utilization and fan boost. On supported Linux hardware, the session runs for 45 minutes at a nominal two-second interval. M1 fits and validates a thermal model from the resulting local history. This release supports calibration and offline forecasting. The desktop fan controller does not use the fitted model. [Model equations and validation](THERMAL_MODELS.md)

## 1. Check readiness

Use your normal account with Thermal Berry's existing fan permissions and the same data directory as the desktop app. Choose **Quit** from the tray, close any other software fan controllers, and confirm that your local GPU workload uses the GPU reported by Thermal Berry. Keep the power source and power profile constant. For repeatable measurements, record the workload version, arguments, and compute backend locally.

From the repository root, with dependencies available locally, run:

```sh
cargo build --locked --offline --release -p thermal-berry-headless
target/release/thermal-berry-headless calibrate --check
```

- **Hardware.** Thermal Berry supports monitoring on multiple device families. Live calibration requires a Linux backend with one writable fan channel or two independently writable channels, each with a stable ID, boost readback, and a tachometer. Check the platform matrix for monitoring and fan-control capabilities, then use preflight to check the detected device. [Platform support](OPERATING_SYSTEMS.md)
- **Preflight.** The check opens the local SQLite database and reads the hardware. Look for `ready: true`, `fan_topology: "single"` or `"dual"`, and `scope: "cpu+gpu"` for a joint session. If the check fails, inspect `fan_preflight_error` and `reading_error`. A competing instance using the same data directory exits with code 2 and reports the lock owner.
- **Fan feedback.** Check boost and RPM in `observation.fans`. A channel at 0% boost and 0 RPM can be idle under firmware control and appears in `spin_up_required`. Missing RPM or 0 RPM at positive boost blocks the session.
- **Scope.** A joint fit requires temperature and utilization for both chips. An idle GPU can report 0% utilization. If either GPU signal is missing at startup, calibration selects `cpu-only`. Use `--cpu-only` with the check and capture commands to request that scope explicitly.

## 2. Record the session

```sh
target/release/thermal-berry-headless calibrate
```

Stay with the machine. The CLI acquires a systemd sleep inhibitor before changing boost. If any fan is idle, it requests maximum boost and allows up to 10 seconds for every tachometer to confirm rotation. Wait for the first terminal setpoints, then start the local workloads. Adjust CPU and GPU utilization independently as prompted. In a CPU-only session, run only the CPU workload. The CLI sets the fan boosts.

| Input | Time per level | Repeating sequence |
| --- | ---: | --- |
| CPU utilization | 4 min | 15%, 55%, 85% |
| GPU utilization, joint scope | 3 min | 85%, 15%, 55% |
| F1 boost | 120 s | 40%, 80%, 55%, 70% |
| F2 boost, two channels | 154 s | 70%, 40%, 80%, 55% |

The CLI prints the stable IDs assigned to F1 and F2 in sorted order. In a joint fit, each fan can affect both temperatures regardless of its display label. On every tick the recorder writes the requested boosts, then reads back all channels. A shared register that cannot hold two distinct settings causes a readback failure.

A nominal session contains 1,350 observations. The complete readings must span at least 44 min 56 s, with 1–4 s between them. Each fan needs four measured, rounded boost levels at least five percentage points apart. For two fans, each must also reach two separated levels while the other stays at a fixed level. Each modeled load must reach the low (<30%), medium (30% to <70%), and high (≥70%) bands. Joint sessions also require low CPU with high GPU and high CPU with low GPU. Each qualifying level, band, or combination needs at least three observations. M1 repeats these excitation checks on the training portion. The terminal percentages are workload targets. The checks use the measured values. [Recorder](../crates/thermal-berry-core/src/calibration.rs) · [Input validation](../crates/thermal-berry-core/src/identify.rs)

### Interruption and recovery

Stop the workloads when the CLI prompts you or the session ends for any reason. Use **Ctrl+C** to stop early. SIGTERM and SIGHUP trigger the same cleanup. Capture stops on a sensor fault, a missing required temperature, a temperature below 0 °C or at least 85 °C, loss of rotation or fan feedback, a boost mismatch, an invalid clock interval, or loss of the sleep inhibitor. The temperature limit applies to available GPU readings even in CPU-only scope.

A missing utilization reading can be retried once near the end of its two-second tick. The recorder first checks the temperature and fan signals, holds the last applied boost, and takes a fresh reading with the 500 ms sensor deadline. It stores a recovered reading at its actual timestamp. If the retry is unavailable or utilization remains missing, the error identifies `cpu_percent`, `gpu_percent`, or both.

On normal completion, the recorder returns control to firmware. On failure after a fan write, it attempts maximum cooling before releasing each channel, even if a write to another channel failed. Errors identify the affected channel. After SIGKILL or a system failure, the embedded controller can retain the last boost after the process lock is released. Stop the workloads, reopen Thermal Berry, select **Disable fan control** from the tray, and verify the firmware handoff before repeating the session.

## 3. Fit and inspect the model

After a successful capture, substitute the two Unix millisecond timestamps printed by the CLI and include `--cpu-only` if the CLI prints it.

```sh
target/release/thermal-berry-headless identify --from START_MS --to END_MS
```

The JSON report contains the scope, ordered terms and coefficients, fan IDs when available, per-chip errors, baseline scores, and empirical error bands at 30, 60, and 300 s when available. For dual channels, `model.fan_ids` gives the F1/F2 order. Check `accepted` and the command's exit status. A rejected fit exits with an error. A successful SQLite fit saves the accepted equations and fan mapping in one transaction. If a write fails, the transaction rolls back.

The desktop app and CLI share `$XDG_DATA_HOME/thermal-berry/thermal-berry.db` (default `~/.local/share/thermal-berry/thermal-berry.db`). On Linux, the application data directory and database use permissions `0700` and `0600`. Sensor and load records for each tick are stored together. Run identification before the configured retention period expires (seven days by default). Measurements, fitting, and storage are local.

## Analyze a capture from a file

Use `identify --input` with a local JSONL file on Linux, Windows, or macOS. The report goes to standard output and the model stays in the report. The limits are 16 MiB, 20,000 observations, and 4 KiB per line. Supply one observation per line with strictly increasing Unix millisecond timestamps and `"mode":"manual"`. The fitter checks recorded temperatures in [0, 90) °C, boost in [30, 100]%, and positive RPM. Live capture uses the stricter 85 °C cutoff above. For two channels, include both stable IDs with their own boost and RPM. Omit the scalar `fan_percent` and `rpm` fields or set them to `null`.

```json
{"timestamp_ms":2000,"cpu_temp_c":53.0,"gpu_temp_c":49.0,"cpu_percent":15.0,"gpu_percent":84.0,"fans":[{"id":"fan1","percent":40.0,"rpm":2100},{"id":"fan2","percent":70.0,"rpm":3300}],"mode":"manual"}
```

Legacy single-channel files can use scalar fan fields. With `--cpu-only`, GPU temperature and utilization may be omitted or set to `null`.

```json
{"timestamp_ms":2000,"cpu_temp_c":53.0,"gpu_temp_c":49.0,"cpu_percent":15.0,"gpu_percent":84.0,"fan_percent":40.0,"rpm":2100,"mode":"manual"}
```

```sh
target/release/thermal-berry-headless identify --input session.jsonl
```

To export a Linux capture, open the database from a private directory:

```sh
sqlite3 -readonly "${XDG_DATA_HOME:-$HOME/.local/share}/thermal-berry/thermal-berry.db"
```

At the SQLite prompt, run the following with the timestamps printed by `calibrate`.

```sql
.mode list
.headers off
.once session.jsonl
SELECT json_object(
    'timestamp_ms', l.timestamp_ms,
    'cpu_temp_c', l.cpu_temp_c, 'gpu_temp_c', l.gpu_temp_c,
    'cpu_percent', l.cpu_percent, 'gpu_percent', l.gpu_percent,
    'fan_percent', l.fan_percent, 'rpm', l.rpm, 'mode', l.mode,
    'mem_percent', l.mem_percent, 'gpu_mem_percent', l.gpu_mem_percent,
    'gpu_power_w', l.gpu_power_w,
    'fans', json((SELECT json_group_array(json_object(
        'id', f.fan_id, 'percent', f.boost_percent, 'rpm', f.rpm))
        FROM fan_readings AS f WHERE f.timestamp_ms = l.timestamp_ms))
)
FROM load_readings AS l
WHERE l.timestamp_ms BETWEEN START_MS AND END_MS
ORDER BY l.timestamp_ms;
```
