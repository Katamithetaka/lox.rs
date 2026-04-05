use common::global_index_type;


#[derive(Default)]
pub struct GlobalTable {
    names: Vec<(String, bool)>,
}

impl GlobalTable {
    pub fn new() -> GlobalTable {
        Default::default()
    }

    pub fn predeclare(&mut self, name: &str) -> global_index_type {
        if let Some(i) = self.names.iter().position(|n| n.0 == name) {
            return i as global_index_type;
        }
        let i = self.names.len() as global_index_type;
        self.names.push((name.to_string(), false));
        i
    }

    pub fn declare(&mut self, index: usize) {
        self.names[index].1 = true;
    }

    pub fn resolve(&self, name: &str) -> Option<global_index_type> {
        self.names.iter().position(|n| n.0 == name).map(|i| i as global_index_type)
    }

    pub fn resolve_declared(&self, name: &str) -> Option<global_index_type> {
        self.names.iter().position(|n| n.0 == name && n.1).map(|i| i as global_index_type)
    }

    pub fn len(&self) -> usize {
        self.names.len()
    }
}
