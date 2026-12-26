/// The plural form resolution rule of the target language.
///
/// This corresponds to the PO `Plural-Forms` header, for example
/// `nplurals=2; plural=(n != 1);`.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CatalogPluralRules {
    /// Total number of plural forms, including the singular form.
    pub nplurals: usize,
    /// Expression selecting the plural form from `n`.
    pub expr: String,
}

impl Default for CatalogPluralRules {
    fn default() -> Self {
        Self {
            nplurals: 1,
            expr: String::from("0"),
        }
    }
}

/// Error returned when parsing plural rules.
#[non_exhaustive]
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum PluralRulesError {
    /// The `nplurals` value is not a valid integer.
    InvalidNplurals {
        /// The invalid value.
        value: String,
        /// The underlying integer parsing error.
        source: std::num::ParseIntError,
    },
    /// A rule entry is not recognized.
    UnrecognizedEntry {
        /// The unrecognized entry.
        entry: String,
    },
    /// A rule segment could not be parsed.
    InvalidRule {
        /// The invalid rule.
        rule: String,
    },
    /// `nplurals` is zero.
    ZeroNplurals,
    /// The plural rule expression is empty.
    EmptyPluralExpression,
    /// `nplurals` is missing.
    MissingNplurals,
    /// The plural rule expression is missing.
    MissingPluralExpression,
}

impl std::fmt::Display for PluralRulesError {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "invalid plural rules: ")?;
        match self {
            Self::InvalidNplurals { value, .. } => write!(f, "cannot parse nplurals: {value}"),
            Self::UnrecognizedEntry { entry } => write!(f, "unrecognized entry {entry}"),
            Self::InvalidRule { rule } => write!(f, "cannot parse {rule}"),
            Self::ZeroNplurals => write!(f, "nplurals equals to zero"),
            Self::EmptyPluralExpression => write!(f, "plural rule expression is empty"),
            Self::MissingNplurals => write!(f, "nplurals does not exist"),
            Self::MissingPluralExpression => write!(f, "plural rule expression does not exist"),
        }
    }
}

impl std::error::Error for PluralRulesError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::InvalidNplurals { source, .. } => Some(source),
            _ => None,
        }
    }
}

impl CatalogPluralRules {
    /// Parse a `Plural-Forms` value such as `nplurals=2; plural=(n != 1);`.
    ///
    /// # Errors
    ///
    /// Returns [`PluralRulesError`] if an entry is unrecognized or malformed, `nplurals` is
    /// missing, zero, or not an integer, or the plural expression is missing or empty.
    pub fn parse(rules: &str) -> Result<Self, PluralRulesError> {
        let mut nplurals: Option<usize> = None;
        let mut expr: Option<&str> = None;
        for rule in rules.split(';') {
            let rule = rule.trim();
            if rule.is_empty() {
                continue;
            }
            if let Some((key, value)) = rule.split_once('=') {
                match key {
                    "nplurals" => {
                        let parsed: usize =
                            value
                                .parse()
                                .map_err(|source| PluralRulesError::InvalidNplurals {
                                    value: value.to_string(),
                                    source,
                                })?;
                        nplurals = Some(parsed);
                    }
                    "plural" => {
                        expr = Some(value);
                    }
                    unrecognized => {
                        return Err(PluralRulesError::UnrecognizedEntry {
                            entry: unrecognized.to_string(),
                        });
                    }
                }
            } else {
                return Err(PluralRulesError::InvalidRule {
                    rule: rule.to_string(),
                });
            }
        }
        if let (Some(nplurals), Some(expr)) = (nplurals, expr) {
            if nplurals == 0 {
                Err(PluralRulesError::ZeroNplurals)
            } else if expr.is_empty() {
                Err(PluralRulesError::EmptyPluralExpression)
            } else {
                Ok(CatalogPluralRules {
                    nplurals,
                    expr: String::from(expr),
                })
            }
        } else if nplurals.is_none() {
            Err(PluralRulesError::MissingNplurals)
        } else if expr.is_none() {
            Err(PluralRulesError::MissingPluralExpression)
        } else {
            std::unreachable!();
        }
    }

    /// Format the rules as a `Plural-Forms` value.
    pub fn dump(&self) -> String {
        format!("nplurals={}; plural={};", self.nplurals, self.expr)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::error::Error;

    #[test]
    fn invalid_nplurals_preserves_parse_int_source() {
        let error = CatalogPluralRules::parse("nplurals=abc; plural=0;").unwrap_err();
        assert!(matches!(error, PluralRulesError::InvalidNplurals { .. }));
        assert!(error.source().is_some());
        assert!(error.to_string().contains("abc"));
    }
}
