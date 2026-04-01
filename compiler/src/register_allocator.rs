
pub struct RegisterAllocator {
    next: u8,       // next free register
    local_count: u8, // how many are pinned as locals
}

impl RegisterAllocator {

    pub fn new() -> RegisterAllocator {
        RegisterAllocator {
            next: 0,
            local_count: 0,
        }
    }

    pub fn alloc_temp(&mut self) -> u8 {
        let r = self.next;
        self.next += 1;
        r
    }
    pub fn free_temp(&mut self) {
        self.next -= 1; // temps are always freed in LIFO order
    }
    pub fn alloc_local(&mut self) -> u8 {
        let r = self.next;
        self.next += 1;
        self.local_count += 1;
        r
    }
}
