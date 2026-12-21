//! Hand-written changelogs in the Keep a Changelog form: a `CHANGELOG.md`
//! of `## [version]` sections read for release notes and closed for a
//! release, and the change files a pull request adds instead of editing the
//! shared `## [Unreleased]` section, joined into the changelog when it
//! closes.
//!
//! ```
//! use cargo_enshwick::changelog::{Fragment, join};
//!
//! let fragment = Fragment::parse("### Fixed\n\n- A crash on load.\n")?;
//! let changelog = "# Changelog\n\n## [Unreleased]\n\n## [0.1.0]\n\n- First.\n";
//! let joined = join(changelog, "0.1.1", "2026-11-13", &[fragment])?;
//! assert!(joined.contains("## [0.1.1] - 2026-11-13\n\n### Fixed\n\n- A crash on load.\n"));
//! # Ok::<(), cargo_enshwick::changelog::Error>(())
//! ```

/// A package's changelog, beside its `Cargo.toml`.
pub const CHANGELOG: &str = "CHANGELOG.md";
/// The folder of a package's change files, beside its `Cargo.toml`: one
/// Markdown file per pull request.
pub const CHANGES: &str = "changes";
/// The section of the changes no release carries yet.
pub const UNRELEASED: &str = "Unreleased";
/// The Keep a Changelog headings, in the order a section lists them.
pub const HEADINGS: [&str; 6] = [
    "Added",
    "Changed",
    "Deprecated",
    "Removed",
    "Fixed",
    "Security",
];
/// The warning every alpha's release notes open with.
pub const ALPHA_WARNING: &str = "\
> [!WARNING]
> This is an alpha. Before 1.0 anything may change, including the API, the
> ABI, file layouts, settings and mod ids. Mods built for one alpha may need a
> rebuild for the next. Back up your saves.
";

/// Why a changelog or a change file does not read or close.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum Error {
    /// Changes wait under Unreleased.
    #[error("changes under Unreleased; close them as `## [{0}]` first")]
    Open(String),
    /// The version has no heading.
    #[error("no section `## [{0}]`")]
    NoSection(String),
    /// The version has a section and more changes wait under Unreleased.
    #[error(
        "{0} is closed already and has changes under Unreleased; move them into its section by hand"
    )]
    ClosedAlready(String),
    /// The changelog has no Unreleased section.
    #[error("no `## [Unreleased]` section")]
    NoUnreleased,
    /// The version's section holds entries outside the form of change
    /// files, so more cannot join it.
    #[error("the section `## [{0}]` does not read as change files; join them into it by hand")]
    NotJoinable(String),
    /// Changes were written under Unreleased by hand.
    #[error("changes under Unreleased; a pull request adds them as a file in `changes/`")]
    HandEdited,
    /// A change file breaks its form.
    #[error("line {line}: {why}")]
    Fragment {
        /// The line, from 1.
        line: usize,
        /// What is wrong there.
        why: &'static str,
    },
}

/// Where the body of the `## [version]` section starts and ends: after its
/// heading's line, up to the next section or the link definitions at the
/// file's foot.
#[must_use]
pub fn span(changelog: &str, version: &str) -> Option<(usize, usize)> {
    heading(changelog, version).map(|(_, start, end)| (start, end))
}

/// Where the `## [version]` heading's line starts, and its section's body
/// as [`span`] gives it.
fn heading(changelog: &str, version: &str) -> Option<(usize, usize, usize)> {
    let heading = format!("## [{version}]");
    let mut offset = 0;
    let mut at = None;
    for line in changelog.split_inclusive('\n') {
        if let Some((at, start)) = at {
            let definition = line.starts_with('[') && line.contains("]: ");
            if line.starts_with("## ") || definition {
                return Some((at, start, offset));
            }
        } else if line.starts_with(&heading) {
            at = Some((offset, offset + line.len()));
        }
        offset += line.len();
    }
    at.map(|(at, start)| (at, start, changelog.len()))
}

/// The body of the `## [version]` section, trimmed; `None` without one or
/// when it is empty.
#[must_use]
pub fn section<'a>(changelog: &'a str, version: &str) -> Option<&'a str> {
    span(changelog, version)
        .map(|(start, end)| changelog[start..end].trim())
        .filter(|s| !s.is_empty())
}

/// The section of `version` in a changelog closed as it, `None` when it is
/// empty, so a release never ships changes its notes leave out.
///
/// # Errors
///
/// When changes wait under Unreleased or the version has no heading.
pub fn closed<'a>(changelog: &'a str, version: &str) -> Result<Option<&'a str>, Error> {
    if section(changelog, UNRELEASED).is_some() {
        return Err(Error::Open(version.to_owned()));
    }
    if heading(changelog, version).is_none() {
        return Err(Error::NoSection(version.to_owned()));
    }
    Ok(section(changelog, version))
}

/// The `changelog` with what is under Unreleased moved under
/// `## [version] - date`, Unreleased left empty above it; `None` when
/// nothing is under Unreleased.
///
/// An empty heading of the version is dropped, so a stray one never blocks
/// the round that releases the version.
///
/// # Errors
///
/// When the version has a section with changes already: a second heading
/// would hide the first from its notes.
pub fn close(changelog: &str, version: &str, date: &str) -> Result<Option<String>, Error> {
    if section(changelog, UNRELEASED).is_none() {
        return Ok(None);
    }
    let stripped;
    let changelog = match heading(changelog, version) {
        Some((at, start, end)) if changelog[start..end].trim().is_empty() => {
            stripped = format!("{}{}", &changelog[..at], &changelog[end..]);
            stripped.as_str()
        }
        _ => changelog,
    };
    if heading(changelog, version).is_some() {
        return Err(Error::ClosedAlready(version.to_owned()));
    }
    let Some((start, end)) = span(changelog, UNRELEASED) else {
        return Ok(None);
    };
    let body = changelog[start..end].trim();
    Ok(Some(format!(
        "{}\n## [{version}] - {date}\n\n{body}\n\n{}",
        &changelog[..start],
        &changelog[end..]
    )))
}

/// The `changelog` with the `fragments` joined under `## [version] - date`.
///
/// Each heading's entries come in the order of the fragments; without
/// fragments the heading stands alone, as for a release with no change of
/// the package's own. When the version is closed already, the fragments
/// join its section after the entries there, so a change file merged after
/// the close joins on a second run; an empty heading of the version, such
/// as the bare one release-plz writes, is replaced, as [`close`] does,
/// keeping its own date when no fragment joins it.
///
/// # Errors
///
/// When the changelog has no Unreleased section, holds changes there
/// written by hand, or has a section of the version that does not read as
/// change files do.
pub fn join(
    changelog: &str,
    version: &str,
    date: &str,
    fragments: &[Fragment],
) -> Result<String, Error> {
    span(changelog, UNRELEASED).ok_or(Error::NoUnreleased)?;
    if hand_edited(changelog) {
        return Err(Error::HandEdited);
    }
    let stripped;
    let mut changelog = changelog;
    let mut date = date;
    if let Some((at, start, end)) = heading(changelog, version) {
        let body = changelog[start..end].trim();
        if body.is_empty() && fragments.is_empty() {
            let dated = changelog[at..start]
                .trim_end()
                .strip_prefix(&format!("## [{version}] - "))
                .filter(|text| is_date(text));
            date = dated.unwrap_or(date);
        }
        if !body.is_empty() {
            if fragments.is_empty() {
                return Ok(changelog.to_owned());
            }
            let closed =
                Fragment::parse(body).map_err(|_| Error::NotJoinable(version.to_owned()))?;
            let all: Vec<Fragment> = std::iter::once(closed)
                .chain(fragments.iter().cloned())
                .collect();
            return Ok(format!(
                "{}\n{}\n{}",
                &changelog[..start],
                Fragment::merged(&all),
                &changelog[end..]
            ));
        }
        stripped = format!("{}{}", &changelog[..at], &changelog[end..]);
        changelog = &stripped;
    }
    let (start, end) = span(changelog, UNRELEASED).ok_or(Error::NoUnreleased)?;
    let body = Fragment::merged(fragments);
    let body = if body.is_empty() {
        String::new()
    } else {
        format!("{body}\n")
    };
    Ok(format!(
        "{}\n## [{version}] - {date}\n\n{body}{}",
        &changelog[..start],
        &changelog[end..]
    ))
}

/// Whether `text` is a date as `YYYY-MM-DD`, the form a closed section's
/// heading gives.
///
/// ```
/// use cargo_enshwick::changelog::is_date;
///
/// assert!(is_date("2026-11-13"));
/// assert!(!is_date("13.11.2026"));
/// ```
#[must_use]
pub fn is_date(text: &str) -> bool {
    let bytes = text.as_bytes();
    bytes.len() == 10
        && bytes.iter().enumerate().all(|(at, byte)| match at {
            4 | 7 => *byte == b'-',
            _ => byte.is_ascii_digit(),
        })
}

/// Whether `changelog` holds changes under Unreleased, which a pull request
/// adds as a change file instead.
#[must_use]
pub fn hand_edited(changelog: &str) -> bool {
    section(changelog, UNRELEASED).is_some()
}

/// One change file: entries under Keep a Changelog headings, as the
/// section of a release lists them.
///
/// ```
/// use cargo_enshwick::changelog::Fragment;
///
/// assert!(Fragment::parse("### Added\n\n- A call.\n").is_ok());
/// assert!(Fragment::parse("- A change without a heading.\n").is_err());
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Fragment {
    /// Each entry as its index in [`HEADINGS`] and its text, continuation
    /// lines included.
    entries: Vec<(usize, String)>,
}

impl Fragment {
    /// Reads a change file: `### <heading>` lines of [`HEADINGS`], each
    /// once, each followed by `- ` entries whose further lines are indented,
    /// and blank lines.
    ///
    /// # Errors
    ///
    /// When a line breaks that form, a heading is unknown or repeated, or
    /// the file holds no entry.
    pub fn parse(text: &str) -> Result<Self, Error> {
        let mut entries: Vec<(usize, String)> = Vec::new();
        let mut current = None;
        let mut seen = Vec::new();
        let mut in_entry = false;
        let mut last = 0;
        for (index, line) in text.lines().enumerate() {
            let fail = |why| Error::Fragment {
                line: index + 1,
                why,
            };
            last = index + 1;
            if line.trim().is_empty() {
                in_entry = false;
            } else if let Some(name) = line.strip_prefix("### ") {
                let at = HEADINGS
                    .iter()
                    .position(|h| *h == name.trim())
                    .ok_or_else(|| {
                        fail("a heading is one of Added, Changed, Deprecated, Removed, Fixed and Security")
                    })?;
                if seen.contains(&at) {
                    return Err(fail("a heading comes once"));
                }
                seen.push(at);
                current = Some(at);
                in_entry = false;
            } else if line.starts_with("- ") {
                let at = current.ok_or_else(|| fail("an entry stands under a heading"))?;
                entries.push((at, line.to_owned()));
                in_entry = true;
            } else if line.starts_with("  ") && in_entry {
                if let Some((_, entry)) = entries.last_mut() {
                    entry.push('\n');
                    entry.push_str(line);
                }
            } else {
                return Err(fail(
                    "a line is a `### ` heading, a `- ` entry, an indented line of one, or blank",
                ));
            }
        }
        if entries.is_empty() {
            return Err(Error::Fragment {
                line: last.max(1),
                why: "a change file holds an entry",
            });
        }
        Ok(Self { entries })
    }

    /// Lists the file's entries in file order, for checks that read what an
    /// entry says; each is its `- ` line with its indented lines.
    ///
    /// # Examples
    ///
    /// ```
    /// use cargo_enshwick::changelog::Fragment;
    ///
    /// let fragment = Fragment::parse("### Fixed\n\n- A bug.\n  Its cause.\n")?;
    /// assert_eq!(fragment.entries().collect::<Vec<_>>(), ["- A bug.\n  Its cause."]);
    /// # Ok::<(), cargo_enshwick::changelog::Error>(())
    /// ```
    pub fn entries(&self) -> impl Iterator<Item = &str> {
        self.entries.iter().map(|(_, entry)| entry.as_str())
    }

    /// The section body of `fragments`: each heading of [`HEADINGS`] that
    /// has entries, in that order, with its entries in the order given.
    fn merged(fragments: &[Self]) -> String {
        let mut out = String::new();
        for (at, heading) in HEADINGS.iter().enumerate() {
            let entries: Vec<&str> = fragments
                .iter()
                .flat_map(|f| &f.entries)
                .filter(|(h, _)| *h == at)
                .map(|(_, entry)| entry.as_str())
                .collect();
            if entries.is_empty() {
                continue;
            }
            if !out.is_empty() {
                out.push('\n');
            }
            out.push_str("### ");
            out.push_str(heading);
            out.push_str("\n\n");
            for entry in entries {
                out.push_str(entry);
                out.push('\n');
            }
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const HEAD: &str = "# Changelog\n\nIntro.\n\n## [Unreleased]\n";
    const RELEASED: &str = "## [0.1.0] - 2026-11-05\n\n### Added\n\n- First.\n";

    #[test]
    fn closing_moves_the_unreleased_changes_under_the_version() {
        let changelog = format!("{HEAD}\n### Fixed\n\n- A bug.\n\n{RELEASED}");
        assert_eq!(
            close(&changelog, "0.1.1", "2026-11-08").unwrap().unwrap(),
            format!("{HEAD}\n## [0.1.1] - 2026-11-08\n\n### Fixed\n\n- A bug.\n\n{RELEASED}")
        );
        let foot = "## [Unreleased]\n\n- A.\n[0.1.0]: https://example.com\n";
        assert_eq!(
            close(foot, "0.1.1", "2026-11-08").unwrap().unwrap(),
            "## [Unreleased]\n\n## [0.1.1] - 2026-11-08\n\n- A.\n\n[0.1.0]: https://example.com\n"
        );
        assert_eq!(
            close(&format!("{HEAD}\n{RELEASED}"), "0.1.1", "2026-11-08"),
            Ok(None)
        );
    }

    #[test]
    fn a_version_closed_already_is_never_closed_twice() {
        let changelog = format!("{HEAD}\n### Fixed\n\n- Late.\n\n{RELEASED}");
        assert_eq!(
            close(&changelog, "0.1.0", "2026-11-08"),
            Err(Error::ClosedAlready("0.1.0".to_owned()))
        );
    }

    #[test]
    fn an_empty_heading_of_the_version_is_replaced_when_it_is_closed() {
        let stray = format!("{HEAD}\n### Fixed\n\n- A bug.\n\n## [0.1.1]\n\n{RELEASED}");
        assert_eq!(
            close(&stray, "0.1.1", "2026-11-09").unwrap().unwrap(),
            format!("{HEAD}\n## [0.1.1] - 2026-11-09\n\n### Fixed\n\n- A bug.\n\n{RELEASED}")
        );
        let nothing_new = format!("{HEAD}\n## [0.1.1]\n\n{RELEASED}");
        assert_eq!(close(&nothing_new, "0.1.1", "2026-11-09"), Ok(None));
        let twice = "## [Unreleased]\n\n- A.\n\n## [0.1.1]\n\n## [0.1.1]\n\n- B.\n";
        assert!(close(twice, "0.1.1", "2026-11-09").is_err());
    }

    #[test]
    fn only_a_link_definition_at_a_line_start_ends_the_section() {
        let changelog = "## [Unreleased]\n\n- Rates: [x]: y.\n[ref] at the start.\n";
        assert_eq!(
            close(changelog, "0.1.1", "2026-11-08").unwrap().unwrap(),
            "## [Unreleased]\n\n## [0.1.1] - 2026-11-08\n\n- Rates: [x]: y.\n[ref] at the start.\n\n"
        );
    }

    #[test]
    fn notes_take_the_closed_section_of_the_version() {
        let changelog = "# Changelog\n\n## [Unreleased]\n\n## [0.2.0] - 2026-11-05\n\n### Added\n\n- More loot.\n\n## [0.1.0]\n\n- First, see [docs].\n\n[docs]: https://example.com/docs\n";
        assert_eq!(
            closed(changelog, "0.2.0"),
            Ok(Some("### Added\n\n- More loot."))
        );
        assert_eq!(closed(changelog, "0.1.0"), Ok(Some("- First, see [docs].")));
    }

    #[test]
    fn notes_refuse_open_changes_and_a_missing_section_and_pass_an_empty_one() {
        let open = "## [Unreleased]\n\n- Next.\n\n## [0.2.0]\n\n- A.\n";
        assert_eq!(closed(open, "0.2.0"), Err(Error::Open("0.2.0".to_owned())));
        let empty = "## [Unreleased]\n\n## [0.2.0]\n\n## [0.1.0]\n\n- A.\n";
        assert_eq!(closed(empty, "0.2.0"), Ok(None));
        assert_eq!(
            closed(empty, "0.3.0"),
            Err(Error::NoSection("0.3.0".to_owned()))
        );
    }

    #[test]
    fn a_change_file_reads_its_headings_and_entries() {
        let fragment =
            Fragment::parse("### Fixed\n\n- A bug,\n  on two lines.\n\n### Added\n- A call.\n")
                .unwrap();
        assert_eq!(
            fragment.entries,
            [
                (4, "- A bug,\n  on two lines.".to_owned()),
                (0, "- A call.".to_owned())
            ]
        );
    }

    #[test]
    fn a_malformed_change_file_names_its_line() {
        let why = |text: &str| match Fragment::parse(text) {
            Err(Error::Fragment { line, why }) => (line, why),
            other => panic!("{other:?}"),
        };
        assert_eq!(why("- No heading.\n").0, 1);
        assert_eq!(why("### Improved\n\n- A.\n").0, 1);
        assert_eq!(why("### Added\n\n- A.\n\n### Added\n\n- B.\n").0, 5);
        assert_eq!(why("### Added\n\nProse.\n").0, 3);
        assert_eq!(why("### Added\n\n- A.\n\n  Loose.\n").0, 5);
        assert_eq!(why("## [Unreleased]\n").0, 1);
        assert_eq!(why("### Added\n").1, "a change file holds an entry");
        assert_eq!(why("").1, "a change file holds an entry");
    }

    #[test]
    fn joined_change_files_list_each_heading_once_in_order() {
        let a = Fragment::parse("### Fixed\n\n- Fix a.\n\n### Added\n\n- Add a.\n").unwrap();
        let b = Fragment::parse("### Added\n\n- Add b,\n  more.\n\n### Removed\n\n- Drop b.\n")
            .unwrap();
        let changelog = format!("{HEAD}\n{RELEASED}");
        assert_eq!(
            join(&changelog, "0.1.1", "2026-11-13", &[a, b]).unwrap(),
            format!(
                "{HEAD}\n## [0.1.1] - 2026-11-13\n\n### Added\n\n- Add a.\n- Add b,\n  more.\n\n\
                 ### Removed\n\n- Drop b.\n\n### Fixed\n\n- Fix a.\n\n{RELEASED}"
            )
        );
    }

    #[test]
    fn a_package_without_change_files_gets_the_version_s_heading_alone() {
        let changelog = format!("{HEAD}\n{RELEASED}");
        let joined = join(&changelog, "0.1.1", "2026-11-13", &[]).unwrap();
        assert_eq!(
            joined,
            format!("{HEAD}\n## [0.1.1] - 2026-11-13\n\n{RELEASED}")
        );
        assert_eq!(closed(&joined, "0.1.1"), Ok(None));
        assert_eq!(join(&joined, "0.1.1", "2026-11-13", &[]).unwrap(), joined);
    }

    #[test]
    fn a_change_file_merged_after_the_close_joins_the_closed_section_on_a_second_run() {
        let first = Fragment::parse("### Fixed\n\n- Fix a.\n").unwrap();
        let late =
            Fragment::parse("### Added\n\n- Add late.\n\n### Fixed\n\n- Fix late.\n").unwrap();
        let once = join(
            &format!("{HEAD}\n{RELEASED}"),
            "0.1.1",
            "2026-11-13",
            &[first],
        )
        .unwrap();
        let again = join(&once, "0.1.1", "2026-11-14", &[late]).unwrap();
        assert_eq!(
            again,
            format!(
                "{HEAD}\n## [0.1.1] - 2026-11-13\n\n### Added\n\n- Add late.\n\n\
                 ### Fixed\n\n- Fix a.\n- Fix late.\n\n{RELEASED}"
            )
        );
        assert_eq!(
            closed(&again, "0.1.1"),
            Ok(Some(
                "### Added\n\n- Add late.\n\n### Fixed\n\n- Fix a.\n- Fix late."
            ))
        );
    }

    #[test]
    fn release_plz_s_bare_heading_takes_the_standard_form_without_change_files() {
        let written = "# Changelog\n\n## [Unreleased]\n## [0.1.1] - 2026-11-12\n## [0.1.0] - 2026-11-05\n\n- First.\n";
        let alone = "# Changelog\n\n## [Unreleased]\n## [0.1.1] - 2026-11-12";
        assert_eq!(
            join(written, "0.1.1", "2026-11-13", &[]).unwrap(),
            "# Changelog\n\n## [Unreleased]\n\n## [0.1.1] - 2026-11-12\n\n## [0.1.0] - 2026-11-05\n\n- First.\n"
        );
        assert_eq!(
            join(alone, "0.1.1", "2026-11-13", &[]).unwrap(),
            "# Changelog\n\n## [Unreleased]\n\n## [0.1.1] - 2026-11-12\n\n"
        );
    }

    #[test]
    fn a_second_run_keeps_the_date_of_a_section_without_entries() {
        let closed = "# Changelog\n\n## [Unreleased]\n\n## [0.1.1] - 2026-11-13\n\n## [0.1.0] - 2026-11-05\n\n- First.\n";
        assert_eq!(join(closed, "0.1.1", "2026-11-14", &[]).unwrap(), closed);
    }

    #[test]
    fn an_empty_heading_of_the_version_is_replaced_when_change_files_join() {
        let fragment = Fragment::parse("### Fixed\n\n- A bug.\n").unwrap();
        let stray = format!("{HEAD}\n## [0.1.1]\n\n{RELEASED}");
        assert_eq!(
            join(&stray, "0.1.1", "2026-11-13", &[fragment]).unwrap(),
            format!("{HEAD}\n## [0.1.1] - 2026-11-13\n\n### Fixed\n\n- A bug.\n\n{RELEASED}")
        );
    }

    #[test]
    fn only_a_calendar_shaped_date_is_a_date() {
        assert!(is_date("2026-11-13"));
        for not in ["2026-1-13", "2026/11/13", "2026-11-13 ", "", "abcd-ef-gh"] {
            assert!(!is_date(not), "{not}");
        }
    }

    #[test]
    fn joining_refuses_a_hand_edited_unreleased_section_and_a_closed_version_of_another_form() {
        let fragment = Fragment::parse("### Added\n\n- A.\n").unwrap();
        let edited = format!("{HEAD}\n- By hand.\n\n{RELEASED}");
        assert!(hand_edited(&edited));
        assert_eq!(
            join(&edited, "0.1.1", "d", std::slice::from_ref(&fragment)),
            Err(Error::HandEdited)
        );
        let released = format!("{HEAD}\n{RELEASED}");
        assert!(!hand_edited(&released));
        let prose = format!("{HEAD}\n## [0.1.0] - 2026-11-05\n\nFirst release.\n");
        assert_eq!(
            join(&prose, "0.1.0", "d", std::slice::from_ref(&fragment)),
            Err(Error::NotJoinable("0.1.0".to_owned()))
        );
        assert_eq!(
            join(RELEASED, "0.1.1", "d", &[fragment]),
            Err(Error::NoUnreleased)
        );
    }
}
