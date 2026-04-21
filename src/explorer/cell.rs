use crate::{explorer::outpoint::OutpointArg, formatter};
use anyhow::{Context, anyhow};
use ckb_jsonrpc_types::OutPoint;
use ckb_sdk::CkbRpcClient;

pub fn run_cell(client: &CkbRpcClient, outpoint: &OutpointArg) -> anyhow::Result<()> {
    let tx_hash_vec = hex::decode(outpoint.clone().tx_hash)?;
    let mut tx_hash: [u8; 32] = [0; 32];
    tx_hash.copy_from_slice(&tx_hash_vec);

    let parsed_outpoint = OutPoint {
        tx_hash: tx_hash.into(),
        index: outpoint.index.into(),
    };
    let cell_with_status = client
        .get_live_cell(parsed_outpoint, true)
        .context("Failed to fetch specified cell")?;

    if cell_with_status.status != "live" {
        return Err(anyhow!("Cell not live"));
    }

    let cell = cell_with_status
        .cell
        .ok_or_else(|| anyhow::anyhow!("Cell {} not found", outpoint))?;

    let cell_json = formatter::cell_to_json(&cell);
    println!("{}", serde_json::to_string_pretty(&cell_json)?);
    Ok(())
}
