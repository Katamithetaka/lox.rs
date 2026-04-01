use crate::line_type;

#[derive(Default)]
pub struct LineInfo {
    // (instruction_count, line_number) runs
    runs: Vec<(u16, line_type)>,
}

impl LineInfo {
    pub fn push(&mut self, line: line_type) {
        if let Some(last) = self.runs.last_mut() {
            if last.1 == line {
                last.0 += 1;
                return;
            }
        }
        self.runs.push((1, line));
    }

    pub fn get(&self, instruction_idx: usize) -> line_type {
        let mut remaining = instruction_idx;
        for (count, line) in &self.runs {
            if remaining < *count as usize {
                return *line;
            }
            remaining -= *count as usize;
        }
        unreachable!()
    }
}
