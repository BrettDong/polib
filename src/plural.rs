/// The plural form resolution rule of the target language.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CatalogPluralRules {
    /// Total number of plural forms, including singular form.
    pub nplurals: usize,
    /// The plural form resolution expression in the function of n.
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

/// Error type when parsing invalid plural rules.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum PluralRulesError {
    /// The `nplurals` value is not a valid integer.
    InvalidNPlurals {
        /// The invalid value.
        value: String,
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
    ZeroNPlurals,
    /// The plural rule expression is empty.
    EmptyPluralExpression,
    /// `nplurals` is missing.
    MissingNPlurals,
    /// The plural rule expression is missing.
    MissingPluralExpression,
}

impl std::fmt::Display for PluralRulesError {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "invalid plural rules: ")?;
        match self {
            Self::InvalidNPlurals { value } => write!(f, "cannot parse nplurals: {value}"),
            Self::UnrecognizedEntry { entry } => write!(f, "unrecognized entry {entry}"),
            Self::InvalidRule { rule } => write!(f, "cannot parse {rule}"),
            Self::ZeroNPlurals => write!(f, "nplurals equals to zero"),
            Self::EmptyPluralExpression => write!(f, "plural rule expression is empty"),
            Self::MissingNPlurals => write!(f, "nplurals does not exist"),
            Self::MissingPluralExpression => write!(f, "plural rule expression does not exist"),
        }
    }
}

impl std::error::Error for PluralRulesError {}

impl CatalogPluralRules {
    /// Parse a plural resolution rules from string form stored in PO file.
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
                        nplurals =
                            Some(
                                value
                                    .parse()
                                    .map_err(|_| PluralRulesError::InvalidNPlurals {
                                        value: value.to_string(),
                                    })?,
                            );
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
                Err(PluralRulesError::ZeroNPlurals)
            } else if expr.is_empty() {
                Err(PluralRulesError::EmptyPluralExpression)
            } else {
                Ok(CatalogPluralRules {
                    nplurals,
                    expr: String::from(expr),
                })
            }
        } else if nplurals.is_none() {
            Err(PluralRulesError::MissingNPlurals)
        } else if expr.is_none() {
            Err(PluralRulesError::MissingPluralExpression)
        } else {
            std::unreachable!();
        }
    }

    /// Dump the plural resolution rules to string form to write to a PO file.
    pub fn dump(&self) -> String {
        format!("nplurals={}; plural={};", self.nplurals, self.expr)
    }
}
