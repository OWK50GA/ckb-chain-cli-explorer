use ckb_jsonrpc_types::{BlockView, CellInfo, CellOutput, OutPoint, Script};
use serde::Serialize;

// ── Output structs ────────────────────────────────────────────────────────────

#[derive(Debug, Serialize)]
pub struct BlockOutput {
    pub block_number: u64,
    pub block_hash: String,
    pub transactions: Vec<TxOutput>,
}

#[derive(Debug, Serialize)]
pub struct TxOutput {
    pub tx_hash: String,
    /// Each entry is either "coinbase" or "<tx_hash>:<index>"
    pub inputs: Vec<String>,
    pub outputs: Vec<CellOutputJson>,
}

#[derive(Debug, Serialize)]
pub struct CellOutputJson {
    pub index: usize,
    pub capacity: u64,
    pub lock: ScriptJson,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub type_: Option<ScriptJson>,
}

#[derive(Debug, Serialize)]
pub struct ScriptJson {
    pub code_hash: String,
    pub hash_type: String,
    pub args: String,
}

#[derive(Debug, Serialize)]
pub struct CellJson {
    pub capacity: u64,
    pub lock: ScriptJson,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub type_: Option<ScriptJson>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<String>,
}

// ── Helpers ───────────────────────────────────────────────────────────────────

fn is_coinbase(out_point: &OutPoint) -> bool {
    out_point.index.value() == u32::MAX
        && out_point.tx_hash.0.iter().all(|&b| b == 0)
}

fn format_script(script: &Script) -> ScriptJson {
    // ScriptHashType serializes as snake_case via serde; extract the string value
    let hash_type = serde_json::to_value(&script.hash_type)
        .ok()
        .and_then(|v| v.as_str().map(str::to_owned))
        .unwrap_or_default();

    ScriptJson {
        code_hash: format!("{:#x}", script.code_hash),
        hash_type,
        args: format!("0x{}", hex::encode(script.args.as_bytes())),
    }
}

fn format_cell_output(index: usize, output: &CellOutput) -> CellOutputJson {
    CellOutputJson {
        index,
        capacity: output.capacity.value(),
        lock: format_script(&output.lock),
        type_: output.type_.as_ref().map(format_script),
    }
}

// ── Public API ────────────────────────────────────────────────────────────────

pub fn block_to_json(block: &BlockView) -> BlockOutput {
    let block_number = block.header.inner.number.value();
    let block_hash = format!("{:#x}", block.header.hash);

    let transactions = block
        .transactions
        .iter()
        .map(|tx| {
            let tx_hash = format!("{:#x}", tx.hash);

            let inputs = tx
                .inner
                .inputs
                .iter()
                .map(|input| {
                    if is_coinbase(&input.previous_output) {
                        "coinbase".to_string()
                    } else {
                        let h = format!("{:#x}", input.previous_output.tx_hash);
                        let i = input.previous_output.index.value();
                        format!("{}:{}", h, i)
                    }
                })
                .collect();

            let outputs = tx
                .inner
                .outputs
                .iter()
                .enumerate()
                .map(|(i, output)| format_cell_output(i, output))
                .collect();

            TxOutput {
                tx_hash,
                inputs,
                outputs,
            }
        })
        .collect();

    BlockOutput {
        block_number,
        block_hash,
        transactions,
    }
}

pub fn cell_to_json(cell_info: &CellInfo) -> CellJson {
    let output = &cell_info.output;
    let data = cell_info.data.as_ref().and_then(|d| {
        if d.content.is_empty() {
            None
        } else {
            Some(format!("0x{}", hex::encode(d.content.as_bytes())))
        }
    });

    CellJson {
        capacity: output.capacity.value(),
        lock: format_script(&output.lock),
        type_: output.type_.as_ref().map(format_script),
        data,
    }
}
