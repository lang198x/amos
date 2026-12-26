//! `Wait Key`, which takes nothing.

use crate::kinds;
use crate::parser::{Parser, Skip};

pub(super) fn parse(parser: &mut Parser<'_>) -> Result<(), Skip> {
    parser.start(kinds::WAIT_KEY);
    parser.bump();
    parser.finish();
    Ok(())
}
