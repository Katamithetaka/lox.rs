
#[derive(Default)]
pub struct GlobalTable {
    names: Vec<String>,
}

impl GlobalTable {
    pub fn new() -> GlobalTable {
        Default::default()
    }

    pub fn declare(&mut self, name: &str) -> u8 {
        if let Some(i) = self.names.iter().position(|n| n == name) {
            return i as u8;
        }
        let i = self.names.len() as u8;
        self.names.push(name.to_string());
        i
    }

    pub fn resolve(&self, name: &str) -> Option<u8> {
        self.names.iter().position(|n| n == name).map(|i| i as u8)
    }

    pub fn len(&self) -> usize {
        self.names.len()
    }
}
