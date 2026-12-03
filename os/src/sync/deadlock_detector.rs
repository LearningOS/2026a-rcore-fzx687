use alloc::vec;
use alloc::vec::Vec;
/// deadlock checker
pub struct Deadlock {
    /// mutex_available resources 
    pub mutex_available: Vec<usize>,
    /// allocated resources, mutex_allocation[i][j] refers to thread i has obtained resource j 
    pub mutex_allocation: Vec<Vec<usize>>, 
    /// mutex_need resources, mutex_need[i][j] refers to thread i want to get resource j 
    pub mutex_need: Vec<Vec<usize>>, 
    /// semaphore_available resources 
    pub semaphore_available: Vec<usize>,
    /// allocated resources, mutex_allocation[i][j] refers to thread i has obtained resource j 
    pub semaphore_allocation: Vec<Vec<usize>>, 
    /// mutex_need resources, mutex_need[i][j] refers to thread i want to get resource j 
    pub semaphore_need: Vec<Vec<usize>>, 
    /// is the dead check work?
    pub dead_check: bool,
}

impl Deadlock {
    /// make a new deadlock checker
    pub fn new() -> Self{
        Self {
            mutex_available: Vec::new(),
            mutex_allocation: Vec::new(),
            mutex_need: Vec::new(),
            semaphore_allocation: Vec::new(),
            semaphore_available: Vec::new(),
            semaphore_need: Vec::new(),
            dead_check: false,
        }
    }
    /// mutex_check if there is a deadlock; true refers to there is a deadlock
    pub fn mutex_check(&self) -> bool {
        let mut worker = self.mutex_available.clone();
        let mut finish = vec![false; self.mutex_allocation.len()];
        loop {
            let mut find = false;
            for i in 0..self.mutex_allocation.len() {
                if finish[i] == true {
                    continue;
                }
                let mut check = true;
                for j in 0..worker.len(){
                    if self.mutex_need[i][j] > worker[j] {
                        check = false;
                        break;
                    }
                }
                if check {
                    for j in 0..worker.len() {
                        worker[j] += self.mutex_allocation[i][j];
                    }
                    finish[i] = true;
                    find = true;
                }
            }
            if !find {
                break;
            }
        }
        if let Some(_) = finish.into_iter().find(|flag|{
            !flag.clone()
        }) {
            return true;
        }
        false
    }
    /// semaphore_check if there is a deadlock; true refers to there is a deadlock
    pub fn semaphore_check(&self) -> bool {
        let mut worker = self.semaphore_available.clone();
        let mut finish = vec![false; self.semaphore_allocation.len()];
        loop {
            let mut find = false;
            for i in 0..self.semaphore_allocation.len() {
                if finish[i] == true {
                    continue;
                }
                let mut check = true;
                for j in 0..worker.len(){
                    if self.semaphore_need[i][j] > worker[j] {
                        check = false;
                        break;
                    }
                }
                if check {
                    for j in 0..worker.len() {
                        worker[j] += self.semaphore_allocation[i][j];
                    }
                    finish[i] = true;
                    find = true;
                }
            }
            if !find {
                break;
            }
        }
        if let Some(_) = finish.into_iter().find(|flag|{
            !flag.clone()
        }) {
            return true;
        }
        false
    }

    /// enlarge with the new mutex_id
    pub fn enlarge_mutex(&mut self, mutex_id: usize, max_tid: usize) {
        while self.mutex_available.len() <= mutex_id {
            self.mutex_available.push(0);
        }
        while self.mutex_allocation.len() <= max_tid {
            self.mutex_allocation.push(Vec::new());
        }
        while self.mutex_need.len() <= max_tid {
            self.mutex_need.push(Vec::new());
        }
        for allocate_inner in self.mutex_allocation.iter_mut() {
            while allocate_inner.len() <= mutex_id {
                allocate_inner.push(0);
            }
        }
        for mutex_need_inner in self.mutex_need.iter_mut() {
            while mutex_need_inner.len() <= mutex_id {
                mutex_need_inner.push(0);
            }
        }
    }
    /// enlarge with the new semaphore id
    pub fn enlarge_semaphore(&mut self, semaphore_id: usize, max_tid: usize) {
        while self.semaphore_available.len() <= semaphore_id {
            self.semaphore_available.push(0);
        }
        while self.semaphore_allocation.len() <= max_tid {
            self.semaphore_allocation.push(Vec::new());
        }
        while self.semaphore_need.len() <= max_tid {
            self.semaphore_need.push(Vec::new());
        }
        for allocate_inner in self.semaphore_allocation.iter_mut() {
            while allocate_inner.len() <= semaphore_id {
                allocate_inner.push(0);
            }
        }
        for need_inner in self.semaphore_need.iter_mut() {
            while need_inner.len() <= semaphore_id {
                need_inner.push(0);
            }
        }
    }
}