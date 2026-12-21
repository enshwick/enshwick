//! `cargo xtask notes`: the notes of the loader's GitHub release, the
//! version the workspace carries: for an alpha the warning that anything may
//! change, then how to install, the game version it was checked against,
//! each crate's changelog section of that version and the known issues.

use std::path::{Path, PathBuf};

use cargo_enshwick::changelog::{ALPHA_WARNING, CHANGELOG, CHANGES, closed};

use crate::check::changelog::fragments;
use crate::check::reports::REPORTS;
use crate::{Package, packages, say, workspace_root};

/// The package whose version names the release.
pub(crate) const LOADER: &str = "enshwick-loader";
/// GitHub refuses a release body longer than this, in characters.
const MAX_BODY: usize = 125_000;
/// The repository the release is made in, as the workspace manifest names it.
const REPOSITORY: &str = "https://github.com/enshwick/enshwick";
const INSTALL: &str = "Extract `enshwick.zip` into the folder that holds \
`enshrouded.exe` or `enshrouded_server.exe`. It holds the loader and no mod: \
each mod ships in its own archive.";
/// The start of an alpha's prerelease part, `alpha.N`.
const ALPHA_PRE: &str = "alpha.";

/// The command line `notes` takes.
#[derive(Debug, clap::Args)]
pub(crate) struct Args {
    /// The file to write; `target/notes.md` of the workspace when left out.
    #[arg(long)]
    out: Option<PathBuf>,
    /// The known issues, as Markdown; empty says none are reported. A list
    /// starts with a dash, so the value may.
    #[arg(long, default_value = "", allow_hyphen_values = true)]
    known_issues: String,
}

/// The version the release carries: the loader's, which notes, tag lines
/// and closed changelogs all name.
///
/// # Errors
///
/// When the loader is not among the packages.
pub(crate) fn release_version(packages: &[Package]) -> Result<&str, String> {
    packages
        .iter()
        .find(|p| p.name == LOADER)
        .map(|p| p.version.as_str())
        .ok_or_else(|| format!("no package {LOADER}"))
}

/// Writes the notes `args` ask for; whether it did.
///
/// # Errors
///
/// When the loader is not among the packages, a report or changelog does
/// not read, a changelog is not closed for the version or the notes do not
/// write.
pub(crate) fn run(args: &Args) -> Result<bool, String> {
    let root = workspace_root();
    let out = args
        .out
        .clone()
        .unwrap_or_else(|| root.join("target").join("notes.md"));
    let known_issues = &args.known_issues;
    let packages = packages()?;
    let version = release_version(&packages)?;
    let text = notes(
        version,
        &builds(&root.join(REPORTS))?,
        &changes(&root, &packages, version)?,
        known_issues,
    )?;
    if let Some(dir) = out.parent() {
        std::fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    }
    std::fs::write(&out, text).map_err(|e| format!("{}: {e}", out.display()))?;
    say(&format!(
        "wrote the notes of {version} to {}",
        out.display()
    ));
    Ok(true)
}

/// One game build a compatibility report covers; a report may leave out
/// either number, as the loader's own reading allows. The Steam build only
/// orders reports and is not published.
#[derive(Debug, PartialEq, Eq)]
struct GameBuild {
    side: String,
    game_version: Option<u64>,
    steam_build: Option<u64>,
}

impl GameBuild {
    /// Orders two reports of one side by age: by Steam build when both have
    /// one, since it grows with every build, else by game version.
    fn age(&self, other: &Self) -> std::cmp::Ordering {
        match (self.steam_build, other.steam_build) {
            (Some(a), Some(b)) => a.cmp(&b),
            _ => self
                .game_version
                .cmp(&other.game_version)
                .then(self.steam_build.cmp(&other.steam_build)),
        }
    }
}

/// The newest build of each side among the reports in `dir`, sides in name
/// order: Enshwick supports the latest game version, and older reports stay
/// the test record.
fn builds(dir: &Path) -> Result<Vec<GameBuild>, String> {
    let entries = std::fs::read_dir(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    let mut builds = Vec::new();
    for entry in entries {
        let path = entry.map_err(|e| format!("{}: {e}", dir.display()))?.path();
        if path
            .extension()
            .is_none_or(|ext| !ext.eq_ignore_ascii_case("toml"))
        {
            continue;
        }
        let text =
            std::fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
        builds.push(build(&text).map_err(|e| format!("{}: {e}", path.display()))?);
    }
    builds.sort_by(|a, b| a.side.cmp(&b.side).then(b.age(a)));
    builds.dedup_by(|later, kept| later.side == kept.side);
    Ok(builds)
}

fn build(table: &str) -> Result<GameBuild, String> {
    let table: toml::Table = toml::from_str(table).map_err(|e| e.to_string())?;
    let number = |key: &str| {
        table
            .get(key)
            .and_then(toml::Value::as_integer)
            .and_then(|n| u64::try_from(n).ok())
    };
    Ok(GameBuild {
        side: table
            .get("side")
            .and_then(toml::Value::as_str)
            .ok_or("no side")?
            .to_owned(),
        game_version: number("game_version"),
        steam_build: number("steam_build"),
    })
}

/// One package's changelog section of the release's version.
#[derive(Debug, PartialEq, Eq)]
struct Change {
    package: String,
    /// The package's directory, relative to the repository root.
    dir: String,
    section: String,
}

impl Change {
    /// The section under the package's heading, its headings one level
    /// down; code blocks as they are.
    fn full(&self) -> String {
        let mut text = format!("\n### `{}`\n\n", self.package);
        let mut fenced = false;
        for line in self.section.lines() {
            let start = line.trim_start();
            if start.starts_with("```") || start.starts_with("~~~") {
                fenced = !fenced;
            } else if !fenced
                && line.trim_start_matches('#').starts_with(' ')
                && line.starts_with('#')
            {
                text.push('#');
            }
            text.push_str(line);
            text.push('\n');
        }
        text
    }

    /// The package's heading and a link to its changelog at the release's
    /// tag, for a section too long for the notes.
    fn linked(&self, version: &str) -> String {
        format!(
            "\n### `{}`\n\nToo long for these notes: see [the changelog of `{}`]({REPOSITORY}/blob/v{version}/{}/{CHANGELOG}).\n",
            self.package, self.package, self.dir
        )
    }
}

/// Each package's changelog section of `version`; a package without a
/// changelog, or with an empty section, is left out, and one with change
/// files not joined yet is refused.
fn changes(root: &Path, packages: &[Package], version: &str) -> Result<Vec<Change>, String> {
    let mut changes = Vec::new();
    for package in packages {
        let dir = root.join(&package.dir);
        let path = dir.join(CHANGELOG);
        let text = match std::fs::read_to_string(&path) {
            Ok(text) => text,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => continue,
            Err(e) => return Err(format!("{}: {e}", path.display())),
        };
        if !fragments(&dir)?.is_empty() {
            return Err(format!(
                "{}/{CHANGES}: change files not joined yet; run cargo xtask close first",
                package.dir
            ));
        }
        if let Some(section) =
            closed(&text, version).map_err(|e| format!("{}: {e}", path.display()))?
        {
            changes.push(Change {
                package: package.name.clone(),
                dir: package.dir.clone(),
                section: section.to_owned(),
            });
        }
    }
    if changes.is_empty() {
        return Err(format!("no changelog has a change in {version}"));
    }
    Ok(changes)
}

/// The game version `builds` name, once when several sides share it, else
/// per side, so a side without a report is never implied.
fn checked(builds: &[GameBuild]) -> Result<String, String> {
    let known = |build: &GameBuild| {
        build.game_version.map_or_else(
            || "an unknown game version".to_owned(),
            |n| format!("game version {n}"),
        )
    };
    match builds {
        [] => Err("no compatibility report; notes need the checked game version".to_owned()),
        [first, rest @ ..]
            if !rest.is_empty() && rest.iter().all(|b| b.game_version == first.game_version) =>
        {
            Ok(known(first))
        }
        _ => Ok(builds
            .iter()
            .map(|b| format!("{} on the {}", known(b), b.side))
            .collect::<Vec<_>>()
            .join(" and ")),
    }
}

/// The notes; when they would overflow a release body, the longest
/// sections, one at a time, give way to a link to their changelog until
/// the notes fit.
fn notes(
    version: &str,
    builds: &[GameBuild],
    changes: &[Change],
    known_issues: &str,
) -> Result<String, String> {
    let semver = semver::Version::parse(version).map_err(|e| format!("{version}: {e}"))?;
    if !semver.build.is_empty() {
        return Err(format!(
            "{version} carries build metadata, which only development builds state"
        ));
    }
    let (warning, kind) = if semver.pre.is_empty() {
        (String::new(), "release")
    } else if semver.pre.as_str().starts_with(ALPHA_PRE) {
        (format!("{ALPHA_WARNING}\n"), "alpha")
    } else {
        return Err(format!(
            "{version}: a prerelease is an alpha.N, the only one these notes announce"
        ));
    };
    let mut text = format!(
        "{warning}{INSTALL}\n\n## Game version\n\nThis {kind} was checked against {}.\n",
        checked(builds)?
    );
    text.push_str("\n## What changed\n");
    let none = format!("None reported for this {kind}.");
    let known_issues = Some(known_issues.trim())
        .filter(|s| !s.is_empty())
        .unwrap_or(&none);
    let tail = format!("\n## Known issues\n\n{known_issues}\n");
    let mut sections: Vec<String> = changes.iter().map(Change::full).collect();
    let chars = |s: &str| s.chars().count();
    let mut length = chars(&text) + sections.iter().map(|s| chars(s)).sum::<usize>() + chars(&tail);
    let mut longest: Vec<usize> = (0..sections.len()).collect();
    longest.sort_by_key(|&i| std::cmp::Reverse(chars(&sections[i])));
    for i in longest {
        if length <= MAX_BODY {
            break;
        }
        let linked = changes[i].linked(version);
        length = length - chars(&sections[i]) + chars(&linked);
        sections[i] = linked;
    }
    text.extend(sections);
    text.push_str(&tail);
    if length > MAX_BODY {
        return Err(format!(
            "the notes of {version} have {length} characters; GitHub takes {MAX_BODY} at most"
        ));
    }
    Ok(text)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Debug, clap::Parser)]
    struct Cli {
        #[command(flatten)]
        args: Args,
    }

    #[test]
    fn known_issues_that_open_with_a_list_dash_are_taken_as_the_value() {
        use clap::Parser as _;
        let cli = Cli::try_parse_from(["notes", "--known-issues", "- The map flickers."]).unwrap();
        assert_eq!(cli.args.known_issues, "- The map flickers.");
        assert_eq!(
            Cli::try_parse_from(["notes"]).unwrap().args.known_issues,
            ""
        );
    }

    fn sample() -> Result<String, String> {
        notes(
            "1.0.0-alpha.12",
            &[GameBuild {
                side: "server".to_owned(),
                game_version: Some(1_287_369),
                steam_build: Some(26_430_253),
            }],
            &[change("enshwick", "### Added\n\n- controls (#930)")],
            "",
        )
    }

    fn change(package: &str, section: &str) -> Change {
        Change {
            package: package.to_owned(),
            dir: format!("crates/{package}"),
            section: section.to_owned(),
        }
    }

    #[test]
    fn notes_too_long_link_the_longest_sections_to_their_changelogs() -> Result<(), String> {
        let long = format!("- {}", "x".repeat(MAX_BODY / 2));
        let text = notes(
            "1.0.0",
            &[side("server", 1, 1)],
            &[
                change("enshwick", &format!("{long}{}", "y".repeat(100))),
                change("enshwick-world", "- small"),
                change("cargo-enshwick", &long),
            ],
            "",
        )?;
        assert!(text.chars().count() <= MAX_BODY);
        let linked = |package: &str| {
            format!(
                "### `{package}`\n\nToo long for these notes: see [the changelog of `{package}`](https://github.com/enshwick/enshwick/blob/v1.0.0/crates/{package}/CHANGELOG.md).\n"
            )
        };
        assert!(text.contains(&linked("enshwick")), "{text}");
        assert!(!text.contains(&linked("cargo-enshwick")));
        assert!(text.contains("### `enshwick-world`\n\n- small\n"));
        let order: Vec<usize> = ["`enshwick`", "`enshwick-world`", "`cargo-enshwick`"]
            .iter()
            .filter_map(|p| text.find(&format!("### {p}")))
            .collect();
        assert!(
            order.is_sorted() && order.len() == 3,
            "sections keep their order"
        );
        Ok(())
    }

    #[test]
    fn the_repository_is_the_one_the_workspace_manifest_names() -> Result<(), String> {
        let path = workspace_root().join("Cargo.toml");
        let manifest = std::fs::read_to_string(&path).map_err(|e| e.to_string())?;
        assert!(manifest.contains(&format!("repository = \"{REPOSITORY}\"")));
        Ok(())
    }

    #[test]
    fn the_notes_open_with_the_warning_in_english_only() -> Result<(), String> {
        let text = sample()?;
        assert!(text.starts_with("> [!WARNING]\n> This is an alpha."));
        assert!(text.is_ascii(), "release notes are English only");
        Ok(())
    }

    #[test]
    fn the_notes_list_builds_changes_one_level_down_and_known_issues() -> Result<(), String> {
        let text = sample()?;
        assert!(text.contains(
            "## Game version\n\nThis alpha was checked against game version 1287369 on the server.\n"
        ));
        assert!(!text.contains("26430253"));
        assert!(text.contains("### `enshwick`\n\n#### Added\n\n- controls (#930)\n"));
        assert!(text.ends_with("## Known issues\n\nNone reported for this alpha.\n"));
        Ok(())
    }

    #[test]
    fn the_notes_may_fill_a_github_release_body_but_not_overflow_it() -> Result<(), String> {
        let pick = |issues: &str| {
            notes(
                "1.0.0-alpha.12",
                &[side("server", 1, 1)],
                &[change("enshwick", "- a")],
                issues,
            )
        };
        let base = pick("x")?.chars().count();
        let fits = "x".repeat(MAX_BODY - base + 1);
        assert_eq!(pick(&fits)?.chars().count(), MAX_BODY);
        assert!(pick(&format!("{fits}x")).is_err());
        Ok(())
    }

    #[test]
    fn code_blocks_in_a_section_keep_their_lines() -> Result<(), String> {
        let section = "### Added\n\n```rust\n#[hook]\n# hidden\n```\n#hashtag";
        let text = notes(
            "1.0.0-alpha.12",
            &[side("server", 1, 1)],
            &[change("enshwick", section)],
            "",
        )?;
        assert!(text.contains("#### Added\n\n```rust\n#[hook]\n# hidden\n```\n#hashtag\n"));
        Ok(())
    }

    #[test]
    fn a_build_without_a_number_shows_it_unknown() -> Result<(), String> {
        let text = notes(
            "1.0.0-alpha.12",
            &[build("side = \"client\"\n")?],
            &[change("enshwick", "- a")],
            "",
        )?;
        assert!(text.contains("checked against an unknown game version on the client.\n"));
        Ok(())
    }

    fn side(side: &str, game_version: u64, steam_build: u64) -> GameBuild {
        GameBuild {
            side: side.to_owned(),
            game_version: Some(game_version),
            steam_build: Some(steam_build),
        }
    }

    #[test]
    fn sides_on_different_game_versions_are_named_each() -> Result<(), String> {
        let builds = [side("client", 1_287_369, 1), side("server", 1_283_531, 2)];
        assert_eq!(
            checked(&builds)?,
            "game version 1287369 on the client and game version 1283531 on the server"
        );
        let same = [side("client", 1_287_369, 1), side("server", 1_287_369, 2)];
        assert_eq!(checked(&same)?, "game version 1287369");
        Ok(())
    }

    #[test]
    fn notes_without_a_report_are_refused() {
        assert!(notes("1.0.0-alpha.12", &[], &[], "").is_err());
    }

    #[test]
    fn a_newer_report_without_a_game_version_still_counts_as_newest() {
        let mut builds = [
            side("server", 1_287_369, 26_430_253),
            GameBuild {
                side: "server".to_owned(),
                game_version: None,
                steam_build: Some(26_500_000),
            },
        ];
        builds.sort_by(|a, b| b.age(a));
        assert_eq!(builds[0].steam_build, Some(26_500_000));
    }

    #[test]
    fn only_the_newest_report_of_each_side_counts() -> Result<(), String> {
        let dir = crate::scratch::Scratch::new("notes-builds")?;
        for (file, text) in [
            (
                "server-a.toml",
                "side = \"server\"\ngame_version = 1273043\nsteam_build = 0\n",
            ),
            (
                "server-b.toml",
                "side = \"server\"\ngame_version = 1287369\nsteam_build = 2\n",
            ),
            (
                "server-c.toml",
                "side = \"server\"\ngame_version = 1287369\nsteam_build = 1\n",
            ),
            (
                "client-a.toml",
                "side = \"client\"\ngame_version = 1269579\n",
            ),
            ("notes.txt", "not a report"),
        ] {
            std::fs::write(dir.join(file), text).map_err(|e| e.to_string())?;
        }
        assert_eq!(
            builds(&dir)?,
            [
                GameBuild {
                    side: "client".to_owned(),
                    game_version: Some(1_269_579),
                    steam_build: None,
                },
                side("server", 1_287_369, 2),
            ]
        );
        Ok(())
    }

    fn package(name: &str, dir: &str) -> Package {
        Package {
            name: name.to_owned(),
            dir: dir.to_owned(),
            ..Package::default()
        }
    }

    /// A workspace of its own for this test, with `changelogs` as
    /// `(package dir, CHANGELOG.md)`.
    fn workspace(changelogs: &[(&str, &str)]) -> crate::scratch::Scratch {
        let root = crate::scratch::Scratch::new("notes").unwrap();
        for (dir, text) in changelogs {
            std::fs::create_dir_all(root.join(dir)).unwrap();
            std::fs::write(root.join(dir).join("CHANGELOG.md"), text).unwrap();
        }
        root
    }

    #[test]
    fn the_changes_take_each_closed_changelog_and_skip_packages_without_one() -> Result<(), String>
    {
        let root = workspace(&[
            ("a", "## [Unreleased]\n\n## [1.0.0-alpha.12]\n- a\n"),
            (
                "b",
                "## [Unreleased]\n\n## [1.0.0-alpha.12]\n\n## [1.0.0-alpha.11]\n- old\n",
            ),
        ]);
        let packages = [package("a", "a"), package("b", "b"), package("c", "c")];
        let changes = changes(&root, &packages, "1.0.0-alpha.12")?;
        assert_eq!(
            changes,
            [Change {
                package: "a".to_owned(),
                dir: "a".to_owned(),
                section: "- a".to_owned(),
            }]
        );
        Ok(())
    }

    #[test]
    fn a_changelog_with_change_files_not_joined_is_refused() {
        let root = workspace(&[("g", "## [Unreleased]\n\n## [1.0.0-alpha.12]\n- g\n")]);
        std::fs::create_dir_all(root.join("g").join(CHANGES)).unwrap();
        std::fs::write(
            root.join("g").join(CHANGES).join("late.md"),
            "### Added\n\n- Late.\n",
        )
        .unwrap();
        let refused = changes(&root, &[package("g", "g")], "1.0.0-alpha.12").unwrap_err();
        assert!(refused.contains("cargo xtask close"), "{refused}");
    }

    #[test]
    fn an_unreadable_changelog_is_refused_not_skipped() {
        let root = workspace(&[("f", "## [1.0.0-alpha.12]\n- f\n")]);
        std::fs::create_dir_all(root.join("d").join("CHANGELOG.md")).unwrap();
        let packages = [package("d", "d"), package("f", "f")];
        let refused = changes(&root, &packages, "1.0.0-alpha.12").unwrap_err();
        assert!(refused.contains("CHANGELOG.md"), "{refused}");
    }

    #[test]
    fn a_version_without_a_change_anywhere_is_refused() {
        let root = workspace(&[("e", "## [1.0.0-alpha.12]\n\n## [1.0.0-alpha.11]\n- a\n")]);
        assert!(changes(&root, &[package("e", "e")], "1.0.0-alpha.12").is_err());
    }

    #[test]
    fn a_release_gets_notes_without_the_alpha_warning() -> Result<(), String> {
        let text = notes(
            "1.0.0",
            &[side("server", 1_287_369, 1)],
            &[change("enshwick", "- a")],
            "",
        )?;
        assert!(text.starts_with(INSTALL), "{text}");
        assert!(!text.contains("alpha"), "{text}");
        assert!(
            text.contains("This release was checked against game version 1287369 on the server.\n")
        );
        assert!(text.ends_with("## Known issues\n\nNone reported for this release.\n"));
        Ok(())
    }

    #[test]
    fn a_prerelease_other_than_an_alpha_gets_no_notes() {
        for version in ["1.0.0-beta.1", "1.0.0-rc.1", "1.0.0-alphabet.1"] {
            let refused = notes(version, &[side("server", 1, 1)], &[], "").unwrap_err();
            assert!(refused.contains("alpha.N"), "{version}: {refused}");
        }
    }

    #[test]
    fn a_version_with_build_metadata_gets_no_notes() {
        let refused = notes("1.0.0+build-1", &[side("server", 1, 1)], &[], "").unwrap_err();
        assert!(refused.contains("build metadata"), "{refused}");
        assert!(
            notes(
                "1.0.0-alpha.12+dev.5f647f46",
                &[side("server", 1, 1)],
                &[],
                ""
            )
            .is_err()
        );
    }

    #[test]
    fn a_table_without_a_steam_build_still_names_its_game_version() -> Result<(), String> {
        let build =
            build("name = \"1.0 server (1269579)\"\nside = \"server\"\ngame_version = 1269579\n")?;
        assert_eq!(build.game_version, Some(1_269_579));
        assert_eq!(build.steam_build, None);
        Ok(())
    }

    #[test]
    fn every_report_of_the_loader_reads() -> Result<(), String> {
        let builds = builds(&workspace_root().join(REPORTS))?;
        let sides: Vec<&str> = builds.iter().map(|b| b.side.as_str()).collect();
        assert_eq!(sides, ["client", "server"]);
        Ok(())
    }
}
