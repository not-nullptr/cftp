use std::{convert::Infallible, path::PathBuf, str::FromStr};

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Mkd {
    pub dir: PathBuf,
}

impl FromStr for Mkd {
    type Err = Infallible;

    fn from_str(file: &str) -> Result<Self, Self::Err> {
        Ok(Self {
            dir: PathBuf::from(file.replace("\\", "/")),
        })
    }
}
