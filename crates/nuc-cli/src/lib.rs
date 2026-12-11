//! Command-line interface for `nucrec`.
//!
//! The binary `nuclide` is a thin wrapper around [`run`]. All logic is here, so that it can be
//! tested without starting a process.

use clap::{Parser, Subcommand};
use nuc_core::{Catalog, CoreError, Nuclide, Particle, constants};
use serde::Serialize;
use std::ffi::OsString;
use std::io::{self, Write};
use thiserror::Error;

/// Errors from the command line.
#[derive(Debug, Error)]
pub enum CliError {
    /// Bad command line, or a request for help or version text. Print it with
    /// [`clap::Error::print`] and exit with [`clap::Error::exit_code`].
    #[error(transparent)]
    Usage(#[from] clap::Error),
    /// Bad user input value.
    #[error(transparent)]
    Core(#[from] CoreError),
    /// No model has this id.
    #[error("unknown model '{id}' (valid: {valid})")]
    UnknownModel {
        /// The id given.
        id: String,
        /// The valid ids, comma-separated.
        valid: String,
    },
    /// Output could not be written.
    #[error("cannot write output: {0}")]
    Io(#[from] io::Error),
}

/// Nuclear reaction calculations and nuclear data library production.
#[derive(Debug, Parser)]
#[command(name = "nuclide", version, about)]
struct Cli {
    /// Write output as JSON.
    #[arg(long, global = true)]
    json: bool,

    #[command(subcommand)]
    command: Command,
}

#[derive(Debug, Subcommand)]
enum Command {
    /// Show the identifiers of one or more nuclides (e.g. Fe56, 56Fe, Am242m).
    Info {
        /// Nuclide names.
        #[arg(required = true)]
        nuclides: Vec<String>,
    },
    /// List the light particles (projectiles and ejectiles) and their properties.
    Particles,
    /// List the physical constants used (CODATA 2022).
    Constants,
    /// List the available physics models and their parameters.
    Models {
        /// Show only this model (by id, e.g. ctm).
        id: Option<String>,
    },
}

#[derive(Debug, Serialize)]
struct NuclideInfo {
    name: String,
    symbol: &'static str,
    z: u32,
    n: u32,
    a: u32,
    isomer: u32,
    za: u32,
}

#[derive(Debug, Serialize)]
struct ParticleInfo {
    symbol: &'static str,
    z: u32,
    a: u32,
    spin: String,
    parity: String,
    mass_mev: f64,
}

#[derive(Debug, Serialize)]
struct ConstantInfo {
    name: &'static str,
    value: f64,
    uncertainty: f64,
    unit: &'static str,
}

/// Run the command line given by `args` (the first item is the program name) and write the
/// result to `out`.
///
/// # Errors
/// See [`CliError`].
pub fn run<I, T, W>(args: I, out: &mut W) -> Result<(), CliError>
where
    I: IntoIterator<Item = T>,
    T: Into<OsString> + Clone,
    W: Write,
{
    let cli = Cli::try_parse_from(args)?;
    match cli.command {
        Command::Info { nuclides } => info(&nuclides, cli.json, out),
        Command::Particles => particles(cli.json, out),
        Command::Constants => constants_table(cli.json, out),
        Command::Models { id } => models(id.as_deref(), cli.json, out),
    }
}

/// All models of all model crates. Each crate lists its own models (open for extension).
fn catalog() -> Catalog {
    // Ids are unique: a unit test checks it.
    Catalog::new(nuc_ld::MODELS).expect("model ids are unique")
}

fn models<W: Write>(id: Option<&str>, json: bool, out: &mut W) -> Result<(), CliError> {
    use std::fmt::Write as _;
    let catalog = catalog();
    let selected: Vec<_> = match id {
        Some(id) => vec![catalog.get(id).ok_or_else(|| CliError::UnknownModel {
            id: id.to_owned(),
            valid: catalog.iter().map(|m| m.id).collect::<Vec<_>>().join(", "),
        })?],
        None => catalog.iter().collect(),
    };
    if json {
        return write_json(&selected, out);
    }
    // Writing to a String can not fail.
    let mut text = String::new();
    for m in selected {
        writeln!(text, "{} ({}): {}", m.id, m.kind, m.name).expect("String write");
        writeln!(text, "  reference: {}", m.reference).expect("String write");
        for p in m.parameters {
            let unit = if p.unit.is_empty() { "-" } else { p.unit };
            writeln!(text, "  {:<10} [{unit}] {}", p.name, p.description).expect("String write");
        }
    }
    write_text(&text, out)
}

fn info<W: Write>(names: &[String], json: bool, out: &mut W) -> Result<(), CliError> {
    let infos = names
        .iter()
        .map(|name| {
            let n: Nuclide = name.parse()?;
            Ok(NuclideInfo {
                name: n.to_string(),
                symbol: n.symbol(),
                z: n.z(),
                n: n.n(),
                a: n.a(),
                isomer: n.isomer(),
                za: n.za(),
            })
        })
        .collect::<Result<Vec<_>, CoreError>>()?;
    if json {
        return write_json(&infos, out);
    }
    let mut text = format!(
        "{:<10} {:>4} {:>4} {:>4} {:>6} {:>7}\n",
        "nuclide", "Z", "N", "A", "isomer", "ZA"
    );
    text.extend(infos.iter().map(|i| {
        format!(
            "{:<10} {:>4} {:>4} {:>4} {:>6} {:>7}\n",
            i.name, i.z, i.n, i.a, i.isomer, i.za
        )
    }));
    write_text(&text, out)
}

fn particles<W: Write>(json: bool, out: &mut W) -> Result<(), CliError> {
    let infos: Vec<_> = Particle::ALL
        .iter()
        .map(|p| ParticleInfo {
            symbol: p.symbol(),
            z: p.z(),
            a: p.a(),
            spin: p.spin().to_string(),
            parity: p.parity().to_string(),
            mass_mev: p.mass().as_mev(),
        })
        .collect();
    if json {
        return write_json(&infos, out);
    }
    let mut text = format!(
        "{:<8} {:>2} {:>2} {:>5} {:>6} {:>18}\n",
        "particle", "Z", "A", "spin", "parity", "mass (MeV)"
    );
    text.extend(infos.iter().map(|i| {
        format!(
            "{:<8} {:>2} {:>2} {:>5} {:>6} {:>18.8}\n",
            i.symbol, i.z, i.a, i.spin, i.parity, i.mass_mev
        )
    }));
    write_text(&text, out)
}

fn constants_table<W: Write>(json: bool, out: &mut W) -> Result<(), CliError> {
    use constants as c;
    let table = [
        ("hbar c", c::HBAR_C_MEV_FM, 0.0, "MeV fm"),
        (
            "fine-structure constant",
            c::FINE_STRUCTURE,
            c::FINE_STRUCTURE_UNC,
            "",
        ),
        ("e^2/(4 pi eps0)", c::COULOMB_MEV_FM, 0.0, "MeV fm"),
        ("Boltzmann constant", c::BOLTZMANN_MEV_PER_K, 0.0, "MeV/K"),
        (
            "atomic mass unit",
            c::ATOMIC_MASS_UNIT_MEV,
            c::ATOMIC_MASS_UNIT_MEV_UNC,
            "MeV",
        ),
        (
            "electron mass",
            c::ELECTRON_MASS_MEV,
            c::ELECTRON_MASS_MEV_UNC,
            "MeV",
        ),
        (
            "neutron mass",
            c::NEUTRON_MASS_MEV,
            c::NEUTRON_MASS_MEV_UNC,
            "MeV",
        ),
        (
            "proton mass",
            c::PROTON_MASS_MEV,
            c::PROTON_MASS_MEV_UNC,
            "MeV",
        ),
        (
            "deuteron mass",
            c::DEUTERON_MASS_MEV,
            c::DEUTERON_MASS_MEV_UNC,
            "MeV",
        ),
        (
            "triton mass",
            c::TRITON_MASS_MEV,
            c::TRITON_MASS_MEV_UNC,
            "MeV",
        ),
        (
            "helion mass",
            c::HELION_MASS_MEV,
            c::HELION_MASS_MEV_UNC,
            "MeV",
        ),
        (
            "alpha mass",
            c::ALPHA_MASS_MEV,
            c::ALPHA_MASS_MEV_UNC,
            "MeV",
        ),
    ];
    let infos: Vec<_> = table
        .iter()
        .map(|&(name, value, uncertainty, unit)| ConstantInfo {
            name,
            value,
            uncertainty,
            unit,
        })
        .collect();
    if json {
        return write_json(&infos, out);
    }
    let mut text = format!(
        "CODATA 2022 (uncertainty 0 = exact or derived from exact values)\n\
         {:<24} {:>22} {:>12} unit\n",
        "constant", "value", "uncertainty"
    );
    text.extend(infos.iter().map(|i| {
        format!(
            "{:<24} {:>22.12e} {:>12.2e} {}\n",
            i.name, i.value, i.uncertainty, i.unit
        )
    }));
    write_text(&text, out)
}

/// Write the whole output at once, so that a failed write never leaves a partial table.
fn write_text<W: Write>(text: &str, out: &mut W) -> Result<(), CliError> {
    out.write_all(text.as_bytes())?;
    out.flush()?;
    Ok(())
}

fn write_json<T: Serialize, W: Write>(value: &T, out: &mut W) -> Result<(), CliError> {
    // The output types are plain structs with string keys, so serialization can not fail.
    let mut text = serde_json::to_string_pretty(value).expect("plain structs serialize");
    text.push('\n');
    write_text(&text, out)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run_ok(args: &[&str]) -> String {
        let mut out = Vec::new();
        run(
            std::iter::once("nuclide").chain(args.iter().copied()),
            &mut out,
        )
        .unwrap();
        String::from_utf8(out).unwrap()
    }

    fn run_err(args: &[&str]) -> CliError {
        let mut out = Vec::new();
        run(
            std::iter::once("nuclide").chain(args.iter().copied()),
            &mut out,
        )
        .unwrap_err()
    }

    /// A writer that fails on write or on flush, to test the output error paths.
    struct Broken {
        fail_on_write: bool,
    }
    impl Write for Broken {
        fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
            if self.fail_on_write {
                Err(io::Error::other("broken pipe"))
            } else {
                Ok(buf.len())
            }
        }
        fn flush(&mut self) -> io::Result<()> {
            Err(io::Error::other("cannot flush"))
        }
    }

    #[test]
    fn info_text() {
        let text = run_ok(&["info", "Fe56", "Am242m"]);
        let lines: Vec<_> = text.lines().collect();
        assert_eq!(lines.len(), 3);
        assert!(lines[0].starts_with("nuclide"));
        let fe: Vec<_> = lines[1].split_whitespace().collect();
        assert_eq!(fe, ["Fe56", "26", "30", "56", "0", "26056"]);
        let am: Vec<_> = lines[2].split_whitespace().collect();
        assert_eq!(am, ["Am242m", "95", "147", "242", "1", "95242"]);
    }

    #[test]
    fn info_json() {
        let text = run_ok(&["--json", "info", "56fe"]);
        let v: serde_json::Value = serde_json::from_str(&text).unwrap();
        assert_eq!(v[0]["name"], "Fe56");
        assert_eq!(v[0]["symbol"], "Fe");
        assert_eq!(v[0]["z"], 26);
        assert_eq!(v[0]["n"], 30);
        assert_eq!(v[0]["za"], 26056);
    }

    #[test]
    fn info_bad_nuclide_names_the_input() {
        let err = run_err(&["info", "Xx12"]);
        assert!(matches!(err, CliError::Core(_)));
        assert!(err.to_string().contains("Xx"));
    }

    #[test]
    fn particles_text_and_json() {
        let text = run_ok(&["particles"]);
        assert_eq!(text.lines().count(), 1 + Particle::ALL.len());
        let n: Vec<_> = text.lines().nth(2).unwrap().split_whitespace().collect();
        assert_eq!(n, ["n", "0", "1", "1/2", "+", "939.56542194"]);

        let v: serde_json::Value = serde_json::from_str(&run_ok(&["particles", "--json"])).unwrap();
        assert_eq!(v.as_array().unwrap().len(), 7);
        assert_eq!(v[6]["symbol"], "a");
        assert_eq!(v[6]["spin"], "0");
        assert_eq!(v[6]["mass_mev"], 3_727.379_411_8);
    }

    #[test]
    fn constants_text_and_json() {
        let text = run_ok(&["constants"]);
        assert!(text.starts_with("CODATA 2022"));
        assert!(text.contains("hbar c"));
        assert!(text.contains("1.973269804"));

        let v: serde_json::Value = serde_json::from_str(&run_ok(&["constants", "--json"])).unwrap();
        let rows = v.as_array().unwrap();
        assert_eq!(rows.len(), 12);
        let hbarc = rows.iter().find(|r| r["name"] == "hbar c").unwrap();
        assert!((hbarc["value"].as_f64().unwrap() - 197.326_980_4).abs() < 1.0e-7);
    }

    #[test]
    fn usage_errors_and_help() {
        assert!(matches!(run_err(&[]), CliError::Usage(_)));
        assert!(matches!(run_err(&["info"]), CliError::Usage(_)));
        assert!(matches!(run_err(&["unknown"]), CliError::Usage(_)));
        let help = run_err(&["--help"]);
        assert!(help.to_string().contains("Usage"));
        let version = run_err(&["--version"]);
        assert!(matches!(&version, CliError::Usage(e) if e.exit_code() == 0));
    }

    #[test]
    fn write_failures_are_reported() {
        let commands = [
            vec!["nuclide", "info", "Fe56"],
            vec!["nuclide", "particles"],
            vec!["nuclide", "constants"],
            vec!["nuclide", "--json", "particles"],
            vec!["nuclide", "models"],
        ];
        for args in commands {
            for fail_on_write in [true, false] {
                let mut out = Broken { fail_on_write };
                let err = run(args.clone(), &mut out).unwrap_err();
                assert!(matches!(err, CliError::Io(_)), "{args:?}");
                assert!(err.to_string().contains("cannot write output"));
            }
        }
    }

    #[test]
    fn catalog_ids_are_unique() {
        assert_eq!(catalog().len(), nuc_ld::MODELS.len());
    }

    #[test]
    fn models_text() {
        let text = run_ok(&["models"]);
        assert!(text.starts_with("ctm (level-density): Constant-temperature model\n"));
        assert!(text.contains("reference: A. Gilbert and A. G. W. Cameron"));
        assert!(text.contains("  T          [MeV] nuclear temperature\n"));
        assert!(text.contains("  sigma2     [-] spin cut-off parameter squared\n"));
        assert_eq!(run_ok(&["models", "ctm"]), text);
    }

    #[test]
    fn models_json() {
        let v: serde_json::Value = serde_json::from_str(&run_ok(&["models", "--json"])).unwrap();
        let ctm = v
            .as_array()
            .unwrap()
            .iter()
            .find(|m| m["id"] == "ctm")
            .unwrap();
        assert_eq!(ctm["kind"], "level-density");
        assert_eq!(ctm["parameters"][0]["name"], "T");
        assert_eq!(ctm["parameters"][0]["unit"], "MeV");
    }

    #[test]
    fn unknown_model_lists_valid_ids() {
        let err = run_err(&["models", "xyz"]);
        assert!(matches!(err, CliError::UnknownModel { .. }));
        assert_eq!(err.to_string(), "unknown model 'xyz' (valid: ctm)");
    }
}
