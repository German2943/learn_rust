## what's a macro? how doe sit differ from a function?
     a macro is a feature that writes a block of code during compilation.
     It differs from a funcion primarly in two aspects: the first one is that it is not a call, it is writing the chunk of code that the macro holds in the pre-compiled file. The second one is that a macro is more flexible since it does not take a type-checked value, but any piece of syntax
## What do cargo new and cargo add do, and what is the role of Cargo.toml in a Rust project?
    cargo new creates a project and its configuration file where the needed extern crates will be needed.

    cargo add is to add a new dependency (crate) needed for the project

    Cargo.toml is the cofiguration file that holds the target files/libraries with the "codebase" and the extern crates (dependencies) needed for the project

## What is the differnce between a crate, a package and a dependency?
    A crate is the most elemental compilation unit in Rust: the root source or source files plus all the modules it declares pre-compilation, and the crate is then compiled as a single binary or library. The pre-combination set that defines the crate is the single source file and the items it needs within the project, then handled to a single compiler call as the source root/file. So, a package has its own crate apart from the your own's and then managed in the build process.

    A package is a bundle of one or more crates described in a single Cargo.toml, the direct concecuence is that the deafault and minimun case is having one Cargo.toml file describing the package that also describes the crate(s) for the src of the project. Another way of describing it is that a package is adressed exactly in just one Cargo.toml and a Cargo.toml file adresses one package max. A package itself by having one or more dependencies can end up in a tree of crate(s)

    A dependency is something more abstract, it is a crate or package adressed inside of another package since the latter one needs them to build, which ends up in a tree of compiling units that eventually converge when building

## Rust project structure: map

```
Project (your idea, not a Cargo term)
└── Package (what Cargo builds and manages)
    ├── Cargo.toml (manifest, exactly one per package)
    │   ├── [package]       name, version, edition
    │   └── [dependencies]  other packages this one needs
    │
    ├── Crate (one rustc compilation)
    │   ├── Root file: src/main.rs (binary) or src/lib.rs (library)
    │   └── Modules (namespaces, declared with `mod`)
    │       ├── inline:   mod parser { ... }
    │       └── in files: mod parser;  → src/parser.rs
    │
    └── depends on ──► Dependencies (other packages)
                       ├── Cargo.toml (their own manifest)
                       ├── Their own crate(s)
                       └── Their own dependencies (recursive)
```

## Quick reference

| Term | What it is | Defined by |
|---|---|---|
| Project | Your informal idea of the thing you're building | Nothing (not a Cargo term) |
| Package | Unit Cargo builds and manages | One `Cargo.toml` with `[package]` |
| Crate | Compilation unit, one `rustc` call, one output | A root file plus all `mod`-reachable files |
| Root file | Entry point of a crate | `src/main.rs` or `src/lib.rs` |
| Module | Namespace inside a crate, controls visibility | `mod` declaration |
| Dependency | Another package your package uses | Entry in `[dependencies]` |

## Key rules

- A package has at least one crate: at most one library crate, any number of binary crates.
- Each crate is compiled by its own `rustc` call, in dependency order, and the results are linked at the end.
- Modules are not a compilation unit; the crate is.
- A dependency is always a separate package with its own crate(s), compiled separately from yours.
- Dependency sources: registry (crates.io), `path` (local folder), `git`.
- Optional: a workspace groups several packages under one top-level `Cargo.toml`.


## basic commands
    
    $ rustc main.rs # compile .rs files
    $ ./main #run

    $ cargo new project_name # create a project


    $ cargo build # builds/compiles the project (must be inside the project's top directory)
    $ ./target/debug/project_name # run the project


    $ cargo run # compile and run
    $ cargo check # verifies if the project compiles but does not actually compiles nor generates the binary

    $ cargo build --release makes an optimized binary that runs faster but is slower to compile and harder to debugg since it is no longer a roughly exact translation of the source code
