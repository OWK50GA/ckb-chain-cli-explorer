use crate::explorer::outpoint::OutpointArg;
use clap::{Parser, Subcommand, ValueEnum};

#[derive(Debug, Clone, Copy, Default, ValueEnum, PartialEq)]
pub enum Chain {
    #[default]
    Testnet,
    Mainnet,
}

impl Chain {
    pub fn rpc_url(&self) -> &'static str {
        match self {
            Self::Mainnet => "https://mainnet.ckb.dev",
            Self::Testnet => "https://testnet.ckb.dev",
        }
    }
}

#[derive(Debug, Parser)]
#[command(name = "chain-explorer", version, about)]
pub struct Cli {
    #[arg(
        short = 'c',
        long,
        env = "HOOVER_CHAIN",
        default_value = "testnet",
        global = true
    )]
    pub chain: Chain,

    #[command(subcommand)]
    pub command: Commands,
}

#[derive(Debug, Subcommand)]
pub enum Commands {
    Block,
    Cell {
        #[arg(long, value_name = "TX_HASH:INDEX")]
        outpoint: OutpointArg,
    },
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_rpc_urls_return_correctly() {
        let test_chain = Chain::Testnet;
        assert_eq!(test_chain.rpc_url(), "https://testnet.ckb.dev");

        let main_chain = Chain::Mainnet;
        assert_eq!(main_chain.rpc_url(), "https://mainnet.ckb.dev");
    }

    #[test]
    fn test_default_chain_is_testnet() {
        let new_chain = Chain::default();
        let rpc_url = new_chain.rpc_url();

        assert_eq!(rpc_url, "https://testnet.ckb.dev");
    }
}
