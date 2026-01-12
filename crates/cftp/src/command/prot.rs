use std::{convert::Infallible, str::FromStr};

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Prot {
    pub level: String,
}

impl FromStr for Prot {
    type Err = Infallible;

    fn from_str(file: &str) -> Result<Self, Self::Err> {
        Ok(Self {
            level: file.to_string(),
        })
    }
}
