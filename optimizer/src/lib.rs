use common::{
    chunk::Chunk,
    instructions::{encode_w16, get_w16, unpack_instruction, Instructions},
    line_info::LineInfo,
};

#[derive(Debug, Default, Clone, Copy)]
pub struct OptimizationReport {
    pub removed_instructions: usize,
}

pub fn optimize_chunk(chunk: &mut Chunk) -> OptimizationReport {
    let keep = build_keep_mask(chunk);
    let removed_instructions = keep.iter().filter(|k| !**k).count();

    if removed_instructions == 0 {
        return OptimizationReport::default();
    }

    let (mut old_to_new, next_kept_from) = build_index_maps(&keep);

    let mut new_code = Vec::with_capacity(chunk.code.len() - removed_instructions);
    let mut new_lines = LineInfo::default();

    for (old_idx, instruction) in chunk.code.iter().copied().enumerate() {
        if !keep[old_idx] {
            continue;
        }

        let patched = patch_jump_if_needed(instruction, old_idx, &old_to_new, &next_kept_from);
        old_to_new[old_idx] = Some(new_code.len());
        new_code.push(patched);
        new_lines.push(chunk.lines.get(old_idx));
    }

    chunk.code = new_code;
    chunk.lines = new_lines;

    OptimizationReport { removed_instructions }
}

fn build_keep_mask(chunk: &Chunk) -> Vec<bool> {
    let mut keep = vec![true; chunk.code.len()];
    if chunk.code.is_empty() {
        return keep;
    }

    let live_out = compute_live_out(chunk);

    for (i, instruction) in chunk.code.iter().copied().enumerate() {
        let (op, a, b, _) = unpack_instruction(instruction);

        // 0) remove no-op unconditional jump
        if matches!(op, Instructions::Jump) {
            let (_, _, bx) = get_w16(instruction);
            if u16::cast_signed(bx) == 0 {
                keep[i] = false;
                continue;
            }
        }

        // 1) remove redundant self-move
        if matches!(op, Instructions::Move) && a == b {
            keep[i] = false;
            continue;
        }

        // 2) remove dead pure writes (including most unnecessary moves)
        if let Some(dst) = pure_write_target(instruction) {
            if !live_out[i][dst as usize] {
                keep[i] = false;
            }
        }
    }

    keep
}

fn compute_live_out(chunk: &Chunk) -> Vec<[bool; 256]> {
    let n = chunk.code.len();
    let mut live_in = vec![[false; 256]; n];
    let mut live_out = vec![[false; 256]; n];

    let succs = build_successors(chunk);

    let mut changed = true;
    while changed {
        changed = false;

        for i in (0..n).rev() {
            let (reads, writes) = reads_writes(chunk.code[i]);

            let mut out = [false; 256];
            for &s in &succs[i] {
                for r in 0..256 {
                    out[r] |= live_in[s][r];
                }
            }

            let mut next_in = out;
            for &w in &writes {
                next_in[w as usize] = false;
            }
            for &r in &reads {
                next_in[r as usize] = true;
            }

            if live_out[i] != out || live_in[i] != next_in {
                live_out[i] = out;
                live_in[i] = next_in;
                changed = true;
            }
        }
    }

    live_out
}

fn build_successors(chunk: &Chunk) -> Vec<Vec<usize>> {
    let n = chunk.code.len();
    let mut succs = vec![Vec::new(); n];

    for (i, instruction) in chunk.code.iter().copied().enumerate() {
        let (op, _, bx) = get_w16(instruction);
        match op {
            Instructions::Jump => {
                if let Some(t) = jump_target(i, bx, n) {
                    succs[i].push(t);
                }
            }
            Instructions::JumpIfFalse | Instructions::JumpIfTrue => {
                if i + 1 < n {
                    succs[i].push(i + 1);
                }
                if let Some(t) = jump_target(i, bx, n) {
                    succs[i].push(t);
                }
            }
            Instructions::Return | Instructions::ReturnNil => {
                // no successors
            }
            _ => {
                if i + 1 < n {
                    succs[i].push(i + 1);
                }
            }
        }
    }

    succs
}

fn jump_target(i: usize, bx: u16, n: usize) -> Option<usize> {
    let offset = u16::cast_signed(bx) as isize;
    let target = i as isize + 1 + offset;
    if target >= 0 {
        let t = target as usize;
        if t < n {
            return Some(t);
        }
    }
    None
}

fn pure_write_target(instruction: u32) -> Option<u8> {
    let (op, a, b, c) = unpack_instruction(instruction);
    match op {
        Instructions::LoadConst | Instructions::LoadBool | Instructions::LoadInt => Some(a),
        Instructions::AddI8 | Instructions::SubI8 | Instructions::MulI8 | Instructions::DivI8 => Some(a),
        Instructions::LoadNil if b == 1 && c == 0 => Some(a),
        Instructions::Move => Some(a),
        _ => None,
    }
}

fn reads_writes(instruction: u32) -> (Vec<u8>, Vec<u8>) {
    let (op, a, b, c) = unpack_instruction(instruction);
    match op {
        Instructions::NOP => (vec![], vec![]),
        Instructions::LoadConst | Instructions::LoadBool | Instructions::LoadInt => (vec![], vec![a]),
        Instructions::LoadNil => {
            let writes = (0..b).map(|i| a + i).collect();
            (vec![], writes)
        }
        Instructions::Move => (vec![b], vec![a]),
        Instructions::Neg | Instructions::Not => (vec![b], vec![a]),
        Instructions::AddI8 | Instructions::SubI8 | Instructions::MulI8 | Instructions::DivI8 => (vec![b], vec![a]),
        Instructions::AddI16Assign
        | Instructions::SubI16Assign
        | Instructions::MulI16Assign
        | Instructions::DivI16Assign => (vec![a], vec![a]),
        Instructions::Add
        | Instructions::Sub
        | Instructions::Mul
        | Instructions::Div
        | Instructions::Eq
        | Instructions::Neq
        | Instructions::Lt
        | Instructions::Lte
        | Instructions::Gt
        | Instructions::Gte => (vec![b, c], vec![a]),
        Instructions::JumpIfFalse | Instructions::JumpIfTrue => (vec![a], vec![]),
        Instructions::DefGlobal | Instructions::SetGlobal => (vec![a], vec![]),
        Instructions::GetGlobal => (vec![], vec![a]),
        Instructions::GetUpvalue => (vec![], vec![a]),
        Instructions::SetUpvalue => (vec![b], vec![]),
        Instructions::CloseUpvalue => (vec![a], vec![]),
        Instructions::Closure => (vec![], vec![a]),
        Instructions::Call => {
            let mut reads = vec![a];
            reads.extend((0..b).map(|i| c + 1 + i));
            (reads, vec![c])
        }
        Instructions::CallGlobal => {
            let mut reads = vec![];
            reads.extend((0..b).map(|i| c + 1 + i));
            (reads, vec![c])
        }
        Instructions::CallMethod => {
            let mut reads = vec![a, b];
            reads.extend((0..c).map(|i| a + 1 + i));
            (reads, vec![a])
        }
        Instructions::Return => (vec![a], vec![]),
        Instructions::ReturnNil => (vec![], vec![]),
        Instructions::Class => (vec![], vec![a]),
        Instructions::GetField => (vec![b, c], vec![a]),
        Instructions::SetField => (vec![a, b, c], vec![]),
        Instructions::DefMethod => (vec![a, b, c], vec![]),
        Instructions::Inherit => (vec![a, b], vec![]),
        Instructions::GetSuper => (vec![b, c], vec![a]),
        Instructions::Jump => (vec![], vec![]),
        Instructions::Print => (vec![a], vec![]),
    }
}

fn build_index_maps(keep: &[bool]) -> (Vec<Option<usize>>, Vec<usize>) {
    let len = keep.len();

    let mut old_to_new = vec![None; len];
    let mut new_idx = 0usize;
    for (old_idx, kept) in keep.iter().copied().enumerate() {
        if kept {
            old_to_new[old_idx] = Some(new_idx);
            new_idx += 1;
        }
    }

    // next_kept_from[i] = first kept instruction index >= i, else len
    let mut next_kept_from = vec![len; len + 1];
    let mut next = len;
    for i in (0..len).rev() {
        if keep[i] {
            next = i;
        }
        next_kept_from[i] = next;
    }

    (old_to_new, next_kept_from)
}

fn patch_jump_if_needed(
    instruction: u32,
    old_idx: usize,
    old_to_new: &[Option<usize>],
    next_kept_from: &[usize],
) -> u32 {
    let (op, a, bx) = get_w16(instruction);
    match op {
        Instructions::Jump | Instructions::JumpIfFalse | Instructions::JumpIfTrue => {
            let old_offset = u16::cast_signed(bx) as isize;
            let old_target = (old_idx as isize + 1 + old_offset) as usize;

            let resolved_target = if old_target < old_to_new.len() && old_to_new[old_target].is_some() {
                old_target
            } else {
                let next = if old_target < next_kept_from.len() {
                    next_kept_from[old_target]
                } else {
                    old_to_new.len()
                };
                if next >= old_to_new.len() {
                    // If target is past end, map to last valid next-ip location.
                    old_to_new.len().saturating_sub(1)
                } else {
                    next
                }
            };

            let new_idx = old_to_new[old_idx].unwrap_or(0) as isize;
            let new_target = old_to_new[resolved_target].unwrap_or(0) as isize;
            let new_offset = new_target - (new_idx + 1);

            debug_assert!(new_offset >= i16::MIN as isize && new_offset <= i16::MAX as isize);
            encode_w16(op, a, i16::cast_unsigned(new_offset as i16))
        }
        _ => instruction,
    }
}
