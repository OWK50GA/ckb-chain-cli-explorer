use std::{fmt::Display, str::FromStr};

#[derive(Debug, Clone)]
pub struct OutpointArg {
    pub tx_hash: String,
    pub index: u32,
}

#[derive(Debug)]
pub struct ParseOutpointArgError;

impl Display for OutpointArg {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}:{}", self.tx_hash, self.index)
    }
}

impl Display for ParseOutpointArgError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Invalid outpoint arg or format")
    }
}

impl std::error::Error for ParseOutpointArgError {}

impl FromStr for OutpointArg {
    type Err = ParseOutpointArgError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let parts: Vec<&str> = s.split(':').collect();
        if parts.len() != 2 {
            return Err(ParseOutpointArgError);
        }

        let tx_hash = parts[0].to_string();
        if tx_hash.len() != 64 || !tx_hash.chars().all(|c| matches!(c, '0'..='9' | 'a'..='f')) {
            return Err(ParseOutpointArgError);
        }
        let index = parts[1].parse::<u32>().map_err(|_| ParseOutpointArgError)?;

        Ok(OutpointArg { tx_hash, index })
    }
}
