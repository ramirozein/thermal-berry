# Thermal forecasting models and validation

M1 fits **Sparse Identification of Nonlinear Dynamics (SINDy)** to the temperature response measured during M0. It estimates a CPU equation and, in joint scope, a GPU equation. The two equations can represent shared heat transfer and the influence of each fan on either chip. The report compares SINDy with four reference models to test the value of coupling, nonlinear terms, and recency weighting.

## Model equations

Let $T_c,T_g$ denote temperatures in °C, $L_c,L_g$ denote measured utilization, and $F_j$ denote measured boost for fan channel $j$. Utilization and boost are expressed on a 0–100 scale. RPM verifies rotation and serves as required feedback during calibration. The regression inputs are temperatures, utilization, and boost.

For chip $d\in\{c,g\}$, let $\phi$ be the feature vector and $\xi_d$ its coefficient vector. For a measured interval $\Delta t_k$ in seconds, the discrete model is

$$
T_{d,k+1}=T_{d,k}+\Delta t_k\,\phi(T_k,L_k,F_k)^\mathsf{T}\xi_d.
$$

The joint feature library contains $1$, $T_c,T_g$, $T_c^2,T_g^2$, $L_c,L_c^2,L_g,L_g^2$, and all four products $L_iT_\ell$ for $i,\ell\in\{c,g\}$. Each fan adds $F_j$, $F_jT_c$, $F_jT_g$, and $F_j^2$. This yields 17 candidate terms with one fan and 21 with two. CPU-only scope omits the GPU equation and all GPU-dependent terms, leaving 9 or 12 candidates. Each equation has its own coefficients. In the JSON report, `terms` indexes the coefficient arrays in `model`, including the zero entries. The second fan follows the first in the sorted driver-ID mapping.

Temperature and load cross terms can express thermal coupling when both chips share a cooling path. Load squares and load–temperature products allow the effective heating rate to vary with utilization and temperature. Fan–temperature products allow cooling strength to change with the thermal state, whereas fan squares allow curvature with boost. Sparse regression retains only terms supported by the capture. The coefficients are empirical and specific to the measured machine and operating range. Utilization serves as a proxy for heat generation. [Feature library and integration](../crates/thermal-berry-core/src/model.rs)

### Why these reference models?

All four references start from the same measured temperatures as SINDy and are scored at the same forecast origins where a score is available.

| Model | Mathematical restriction and purpose |
| --- | --- |
| **Persistence** | $\hat T_d(t+h)=T_d(t)$. A zero-rate reference measures how much forecast skill comes from tracking dynamics at all. |
| **Linear autoregressive model with exogenous inputs (ARX)** | Fits an intercept and linear terms for every modeled temperature, load, and boost. The coupled fit measures whether nonlinear features and sparsity improve on linear dynamics. |
| **Independent resistance–capacitance (RC) reference** | An RC-inspired first-order equation for each chip uses an intercept, its own temperature and load, and $F_j$ and $F_jT_d$ for each fan. It tests whether cross-chip temperature and load terms improve on independent thermal states. |
| **Recursive least squares (RLS) with forgetting** | Refits the selected SINDy terms, discounting prior information at each update by $2^{-\Delta t/\tau}$, where $\tau$ is half the training span and $\Delta t$ is the interval at the end of the regression window. It tests whether emphasizing recent measurements improves the same equation structure. |

ARX and RC use the selected regression window. RLS is fitted offline and its coefficients stay fixed during the test forecast. [Reference fits](../crates/thermal-berry-core/src/identify.rs) · [Least-squares solvers](../crates/thermal-berry-core/src/linalg.rs)

## Estimation and forecast evaluation

For each overlapping window of $m\in\{1,5,15\}$ intervals and duration $D=t_{k+m}-t_k$, M1 forms one least-squares row per chip:

$$
\frac{T_{d,k+m}-T_{d,k}}{D}
\approx
\left(\sum_{i=k}^{k+m-1}\frac{\Delta t_i}{D}\,\phi(T_i,L_i,F_i)\right)^\mathsf{T}
\xi_d.
$$

Summing the unfiltered discrete increments preserves the measured input changes within a window and reduces sensitivity to temperature quantization.

Sequentially thresholded least squares (STLSQ) removes one weak term at a time and refits. For each term, the algorithm takes the square root of the increase in mean squared residual that would result from removing it. The weakest term is eligible for removal when this value is at or below a fraction of the training rate RMS. If that term is linear and its square is also eligible, the square is removed first. The fractions tested are 0, 0.002, 0.006, 0.02, 0.06, 0.15, and 0.30.

The two expanding validation folds train on 0–40% and 0–60% of the ordered capture and validate on 40–60% and 60–80%, respectively. Selection minimizes the sum of per-chip one-step and 60 s replay RMSE across both folds. Replay supplies the recorded calibration inputs as they change during the validation window. Among settings within approximately 1% of the minimum loss, the largest threshold fraction is preferred. The selected model is refitted on the first 80% and scored on the final 20%.

In the final evaluation, each forecast holds the utilization and boost observed at its origin constant and advances both temperatures together with forward Euler steps of at most two seconds. One-step error uses the next observation. At 30, 60, and 300 s, the measured target is interpolated to the exact horizon when necessary. RMSE is the square root of the mean squared forecast residual, reported in °C per chip. [Estimation and scoring](../crates/thermal-berry-core/src/identify.rs) · [Forecast implementation](../crates/thermal-berry-core/src/forecast.rs)

### Acceptance and empirical error bands

An accepted SINDy model must have a nonempty, strictly reduced set of terms in each equation. Each modeled chip must achieve one-step RMSE **<1.5 °C** and 60 s RMSE **<3.0 °C**, and ARX and RC must both produce scores. The rate derivatives must be nonnegative with respect to each load and nonpositive with respect to each boost, within numerical tolerance at the corners of the measured operating box. The implementation also checks the direction of the 60 s forecast after increasing each input independently by up to five percentage points from sampled states.

At 30, 60, and 300 s, the reported band centers on the point forecast. Its radius is the empirical 90th percentile of absolute residuals from the model trained on the first 60% and evaluated on the 60–80% block, using the selected hyperparameters. The report gives the fraction of final holdout forecasts inside each band. Coverage is descriptive because forecast origins overlap and future workloads can differ. The five-minute errors and baseline comparisons provide additional context for interpreting an accepted fit. [Acceptance and intervals](../crates/thermal-berry-core/src/identify.rs)

## Synthetic results

The tests generate 1,350 observations per session at two-second intervals, with independent Gaussian temperature noise of standard deviation 0.2 °C in the noisy cases. The synthetic plants use independently coded equations with terms drawn from the candidate library. The common one-fan comparison below uses independent input schedules and yields 269 one-step and 240 one-minute forecast origins. Entries are CPU / GPU RMSE in °C. [Identification tests](../crates/thermal-berry-core/tests/identification.rs)

| One shared fan | 2 s | 30 s | 60 s | 300 s |
| --- | ---: | ---: | ---: | ---: |
| SINDy | 0.269 / 0.260 | 1.145 / 1.014 | 2.775 / 2.216 | 12.242 / 8.782 |
| Persistence | 0.313 / 0.297 | 2.037 / 1.963 | 3.742 / 3.123 | 9.763 / 7.821 |
| Linear ARX | 0.269 / 0.261 | 1.121 / 1.020 | 2.713 / 2.209 | 12.305 / 8.897 |
| Independent RC | 0.288 / 0.274 | 1.517 / 1.561 | 2.915 / 3.113 | 12.253 / 8.149 |
| RLS with forgetting | 0.269 / 0.260 | 1.144 / 1.014 | 2.774 / 2.217 | 12.238 / 8.785 |

SINDy recovered all six active terms per chip in this fixture. The largest relative coefficient errors were 0.756% for CPU and 2.767% for GPU. ARX had the lowest one-minute RMSE for both chips, and persistence had the lowest five-minute RMSE. In a separate test with rapid load changes after the forecast origin, CPU RMSE reached 3.959 °C at 60 s and the fit was rejected.

Both fan configurations passed when driven by the exact M0 schedule. The dual-fan fit recovered seven terms per chip, including an interaction between each fan boost and the chip temperature.

| M0 schedule, SINDy | Active terms per chip | Maximum coefficient error, CPU / GPU | RMSE at 2 s | RMSE at 60 s | RMSE at 300 s |
| --- | ---: | ---: | ---: | ---: | ---: |
| One fan | 6 | 4.30% / 9.21% | 0.269 / 0.260 | 2.785 / 2.820 | 7.105 / 9.358 |
| Two fans | 7 | 4.87% / 9.74% | 0.269 / 0.260 | 2.497 / 2.601 | 7.185 / 8.146 |

In a Linux x86-64 release run, the median of 15 complete fits was 15.8 ms for one fan and 16.9 ms for two. A five-minute joint forecast averaged 3.9 µs over 10,000 calls in either case. The serialized model occupied 361 and 466 bytes, respectively. Run the synthetic tests and benchmark from the repository root:

~~~sh
cargo test --locked --offline --release -p thermal-berry-core --test identification -- --include-ignored --nocapture --test-threads=1
~~~

## Hardware evidence and limits

The model equations use measured signals and fan channel IDs. Thermal Berry supports monitoring across multiple device families, and live calibration requires a Linux backend that meets the fan-control and feedback requirements in the protocol. Valid one- or two-channel JSONL captures can be fitted offline on Linux, Windows, and macOS. [Platform support](OPERATING_SYSTEMS.md) · [Calibration protocol](CALIBRATION.md)

- **Physical observations.** A read-only preflight on one dual-fan Alienware test system reported `ready: true` and `scope: "cpu+gpu"`, with both fans flagged for spin-up. Sustained sampling with real CPU/GPU sensors and simulated fan writes recovered some missing utilization readings after NVIDIA queries hit the 500 ms deadline. The completed capture intervals were 1–4 s. [Calibration tests](../crates/thermal-berry-core/src/calibration.rs)
- **Software safeguards.** Simulated fan tests cover spin-up and timeout, failed readback, stalls, the 85 °C cutoff, utilization retries, interruption and firmware handoff. Integration tests cover the shared desktop/CLI lock, equivalent JSONL and SQLite fits, stable fan mapping, and transactional rollback on a failed model or mapping write. [Calibration tests](../crates/thermal-berry-core/src/calibration.rs) · [Process exclusion](../crates/thermal-berry-headless/tests/exclusion.rs) · [CLI identification](../crates/thermal-berry-headless/tests/identify.rs)
- **Remaining physical validation.** A supervised 45-minute session with actual fan writes and an accepted fit is still pending on the test system. Sensor quantization, ambient variation, and firmware dynamics still need physical validation. AMD monitoring was tested with simulated sysfs. Windows x86-64 passed a build check, with native Windows and macOS tests pending. [Platform support](OPERATING_SYSTEMS.md)
