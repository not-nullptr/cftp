use std::{convert::Infallible, path::PathBuf, str::FromStr};

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Mdtm {
    pub path: PathBuf,
}

impl FromStr for Mdtm {
    type Err = Infallible;

    fn from_str(file: &str) -> Result<Self, Self::Err> {
        Ok(Self {
            path: PathBuf::from(file.replace("\\", "/")),
        })
    }
}
