# Building

Run these commands from the repository root. The kernel needs the pinned sources. The paper builds from its own copies of the shared definitions.

## Check the kernel crate

This task needs Rust and Cargo. The [kernel manifest](../kernel/Cargo.toml) declares MONAD, Q-MUON and Reckon as git dependencies pinned to one commit each. The [crate root](../kernel/src/lib.rs) re-exports them. HENA, which is not a current Cargo dependency, supplies the classical work that Q-HENA takes in by merge at each stage.

The pinned Q-MUON revision uses the same MONAD commit as Q-HENA, so both crates expose the same Rust types. For example, a function expecting `monad_kernel::observer::ResourceVector` from Q-HENA’s direct import also takes the value from `q_muon_kernel::monad_kernel`. When you change either pin, keep both on one MONAD commit.

Reckon's kernel build supplies its pinned Protocol Buffers compiler through Cargo. A separate `protoc` installation is optional; `PROTOC` selects another executable and `PROTOC_INCLUDE` can select its include directory. Q-HENA uses Reckon's default Rust API with its Python binding disabled; this check needs no Python interpreter.

```bash
cargo check --manifest-path kernel/Cargo.toml
```

Success means the kernel crate's dependency re-exports compile. The command runs no quantum swarm, store or recovery mechanism.

If all Cargo dependencies are already cached, use `cargo check --offline --manifest-path kernel/Cargo.toml` to check without network access. For Q-HENA this includes Reckon’s packaged Protocol Buffers compiler dependencies.

## Build the paper

The paper imports MONAD's and Q-MUON's definitions plus Q-HENA's own. The shared build needs Make, Bash and a TeX distribution with `pdflatex` and `bibtex`. The validator requires `pdftotext` to read the finished PDF.

```bash
(cd paper && make all && ./validate.sh)
```

The current paper contains an abstract. The shared definitions reserve `\QuantumSwarmRouting` for the collective and `\QuantumRouting` for the unit. Review the PDF and the validator’s warnings and skipped checks after a successful build. Check for missing references and verify that definitions and mathematical symbols remain readable in the rendered text. Typesetting supplies no experimental result about emergence, recovery or quantum advantage.

Return to the [developer overview](index.md).
