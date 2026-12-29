# Contributing to Thermal Berry

Contributions are welcome, including bug reports, feature proposals, documentation, tests, and code.

All contributions must follow the [project directives](AGENTS.md) on zero telemetry, external services, and security.

Before opening an issue, check for existing reports. Include relevant details such as reproduction steps, expected and actual behavior, operating system, and device model. For substantial changes, open an issue to discuss the approach first.

## Contributing Code

The [React and TypeScript frontend](src/) contains the desktop interface. The [Rust and Tauri backend](src-tauri/src/) handles native commands, sensor readings, and fan control. Hardware integrations live in the [thermal module](src-tauri/src/thermal/).

1. Create a new branch from the existing `dev` branch.
2. Install dependencies with `bun install` and run the app with `bun run tauri dev`.
3. Run the relevant checks, including `bun run build` and `cargo test --locked --workspace` from the repository root when applicable.
4. Open a pull request targeting `dev`. Describe your changes, link any related issue, and report the checks performed. Note any checks you could not run.

After review and integration into `dev`, changes reach `master` when the branch is stable enough for release. Please communicate respectfully and provide constructive feedback.

The `.agents` directory and `skills-lock.json` are excluded from the repository so each contributor can use their own custom skills locally.

## Contributor Licensing and Permissions

Thermal Berry is a public, open-source project maintained by Ramiro Zein C. R. All contributions are welcome and voluntary.

By submitting work for inclusion in this project, you agree to license your contribution to Ramiro Zein C. R. and the public under the [MIT License](LICENSE). This grants a non-exclusive, worldwide, royalty-free permission to use, reproduce, modify, merge, publish, distribute, sublicense, and sell the contributed material, subject to the terms of that license.

You retain copyright in your original work and any rights that cannot lawfully be waived. Contributions do not transfer copyright ownership, confer ownership of the project, or create any entitlement to compensation, royalties, or decision-making authority, unless separately agreed in writing or required by applicable law.

You understand that submissions and their revision history are public and may be copied, forked, and redistributed. Withdrawing a submission or removing it from the repository does not, by itself, revoke permissions already granted to recipients under the MIT License, subject to applicable law.

## Contributor Responsibilities

By submitting a contribution, you confirm that:

- You authored the material or have sufficient rights to submit and license it under the applicable terms.
- You have obtained any necessary authorization from employers, clients, co-authors, or other rights holders.
- To the best of your knowledge, your contribution does not infringe third-party intellectual property rights or violate confidentiality or contractual obligations.
- You have not included unauthorized proprietary code, confidential information, credentials, or personal data.
- You have identified third-party materials and complied with their licensing and attribution requirements.

For any copied or adapted code, documentation, assets, or data, disclose its source and license in the pull request. Retain required copyright notices and attributions. Do not include material if its provenance, permissions, or compatibility with the project's license cannot be established. These requirements do not override the project's technical and security restrictions.

## Review and Responsibility

The maintainer may request evidence of authorization, reject a contribution, or remove material when its origin, licensing, or compliance is in question. Acceptance of a contribution does not establish that the maintainer has independently verified all third-party rights.

Contributors are responsible for the accuracy of their declarations and for promptly notifying the maintainer of any known or suspected rights violation related to their submissions. The project is provided without warranties, and liability is limited as stated in the MIT License, to the extent permitted by applicable law.

## Contributor Confirmation

Every pull request must include the following confirmation before it can be merged:

- [ ] I have read and agree to this contribution policy. I confirm that I have the necessary rights to submit my contribution and authorize its inclusion and public distribution under the MIT License.
