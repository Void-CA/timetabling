mod delimiter;
mod parser;

#[cfg(test)]
mod tests;

pub(crate) use self::delimiter::detect_delimiter;
pub(crate) use self::parser::parse_rows;
