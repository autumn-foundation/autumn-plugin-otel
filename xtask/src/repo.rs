//! The tasks of this repository. Each CI step runs one of them.

use crate::{SELF_CHECK, Step, Task};

/// The tasks, in the order of `cargo xtask list`.
pub const TASKS: &[Task] = &[
    Task {
        name: "fmt",
        about: "Check the format of each crate.",
        steps: &[Step::Cargo(&["fmt", "--all", "--", "--check"])],
    },
    Task {
        name: "clippy",
        about: "Lint each target with warnings denied.",
        steps: &[Step::Cargo(&[
            "clippy",
            "--locked",
            "--all-targets",
            "--all-features",
            "--",
            "-D",
            "warnings",
        ])],
    },
    Task {
        name: "self-check",
        about: "Lint and test the xtask crate: the task table and the CI guards.",
        steps: SELF_CHECK,
    },
    Task {
        name: "test",
        about: "Run the tests, then the README and API doc examples.",
        steps: &[
            Step::Cargo(&["test", "--locked", "--all-targets", "--all-features"]),
            Step::Cargo(&["test", "--locked", "--doc", "--all-features"]),
        ],
    },
    Task {
        name: "doc",
        about: "Build the API docs with warnings denied.",
        steps: &[Step::CmdEnv(
            "warnings",
            &[("RUSTDOCFLAGS", "-D")],
            &["cargo", "doc", "--locked", "--no-deps", "--all-features"],
        )],
    },
    Task {
        name: "features",
        about: "Lint and test each combination of `grpc`, `http` and `tls`, also no transport. Needs cargo-hack.",
        steps: &[
            Step::Cargo(&[
                "hack",
                "clippy",
                "--feature-powerset",
                "--exclude-features",
                "default",
                "--locked",
                "--all-targets",
                "--",
                "-D",
                "warnings",
            ]),
            Step::Cargo(&[
                "hack",
                "test",
                "--feature-powerset",
                "--exclude-features",
                "default",
                "--locked",
                "--all-targets",
            ]),
        ],
    },
    Task {
        name: "msrv",
        about: "Check each target with all features on the MSRV toolchain (1.97.0).",
        steps: &[Step::Toolchain(
            "1.97.0",
            &["check", "--locked", "--all-targets", "--all-features"],
        )],
    },
    Task {
        name: "latest-deps",
        about: "Update to the newest compatible releases, then run the tests. Changes Cargo.lock: do not commit it.",
        steps: &[
            Step::Cargo(&["update", "--ignore-rust-version"]),
            Step::Cargo(&["test", "--all-targets", "--all-features"]),
        ],
    },
];

/// The tasks of `cargo xtask ci`, in the order of the CI jobs.
pub const CI: &[&str] = &[
    "fmt",
    "clippy",
    "self-check",
    "test",
    "doc",
    "features",
    "msrv",
];

/// The tasks that only run locally. CI does not run them.
pub const LOCAL: &[&str] = &[];
