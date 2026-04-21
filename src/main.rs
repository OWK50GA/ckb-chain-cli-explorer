use chain_explorer_cli::{
    cli::command_parser::{Cli, Commands},
    explorer::{
        blocks::run_blocks,
        cell::run_cell,
    },
};
use clap::Parser;
use ckb_sdk::CkbRpcClient;

fn main() -> anyhow::Result<()> {
    let cli = Cli::parse();
    let client = CkbRpcClient::new(cli.chain.rpc_url());

    match cli.command {
        Commands::Block => run_blocks(&client),
        Commands::Cell { outpoint } => run_cell(&client, &outpoint),
    }
}
