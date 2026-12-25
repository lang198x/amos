//! `inspect`: name the parts of a saved AMOS program without reading its tokens.

use format198x_commodore_amiga_amos::{AmosFile, BODY_START, Family, HEADER_LEN, ParseError};

/// Describes a saved program's family, header and three byte ranges.
/// Each range's end is the offset after its last byte.
pub fn describe(bytes: &[u8]) -> Result<String, ParseError> {
    let file = AmosFile::parse(bytes)?;
    let family = match file.family() {
        Family::Basic => "AMOS Basic",
        Family::Pro => "AMOS Pro",
    };
    let body_end = BODY_START + file.body().len();
    let size = |part: &[u8]| match part.len() {
        1 => "1 byte".to_owned(),
        len => format!("{len} bytes"),
    };
    Ok(format!(
        "family: {family} (not the edition that saved it)\n\
         header: 0..{HEADER_LEN}, \"{}\"\n\
         program: {BODY_START}..{body_end}, {}, tokens not read\n\
         banks: {body_end}..{}, {}, not checked",
        file.header().escape_ascii(),
        size(file.body()),
        bytes.len(),
        size(file.banks()),
    ))
}
