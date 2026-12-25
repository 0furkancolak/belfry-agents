//! Recognises a start from a macOS application bundle, where a double click passes no arguments.

#[cfg(test)]
mod tests;

use std::path::Path;

/// True for `Name.app/Contents/MacOS/program`.
pub fn contains(program: &Path) -> bool {
    let mut folders = program.ancestors().skip(1);
    let mut next_is = |name: &str| folders.next().is_some_and(|folder| folder.ends_with(name));
    let is_program_folder = next_is("MacOS") && next_is("Contents");
    let bundle = folders.next().and_then(Path::extension);
    is_program_folder && bundle.is_some_and(|extension| extension == "app")
}
