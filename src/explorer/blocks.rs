use anyhow::Context;
use ckb_sdk::CkbRpcClient;

use crate::formatter;

pub fn run_blocks(client: &CkbRpcClient) -> anyhow::Result<()> {
    let tip = client
        .get_tip_block_number()
        .context("Failed to fetch tip block number")?;

    let block = client
        .get_block_by_number(tip)
        .context("Failed to fetch latest block")?
        .ok_or_else(|| anyhow::anyhow!("Block #{} not found", tip))?;

    let output = formatter::block_to_json(&block);
    println!("{}", serde_json::to_string_pretty(&output)?);
    Ok(())
}
