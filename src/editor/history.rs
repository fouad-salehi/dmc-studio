use crate::core::scene::Scene;

const LIMIT: usize = 100;

#[derive(Default)]
pub struct History {
    undo_stack: Vec<Scene>,
    redo_stack: Vec<Scene>,
    committed: Scene,
}

impl History {
    pub fn new(scene: &Scene) -> Self {
        Self {
            undo_stack: Vec::new(),
            redo_stack: Vec::new(),
            committed: scene.clone(),
        }
    }

    pub fn rebase(&mut self, scene: &Scene) {
        self.committed = scene.clone();
    }

    pub fn update(&mut self, scene: &Scene, busy: bool) {
        if busy || *scene == self.committed {
            return;
        }
        self.undo_stack.push(self.committed.clone());
        if self.undo_stack.len() > LIMIT {
            self.undo_stack.remove(0);
        }
        self.committed = scene.clone();
        self.redo_stack.clear();
    }

    pub fn undo(&mut self, scene: &mut Scene) -> bool {
        match self.undo_stack.pop() {
            Some(previous) => {
                let current = std::mem::replace(&mut self.committed, previous.clone());
                self.redo_stack.push(current);
                *scene = previous;
                true
            }
            None => false,
        }
    }

    pub fn redo(&mut self, scene: &mut Scene) -> bool {
        match self.redo_stack.pop() {
            Some(next) => {
                let current = std::mem::replace(&mut self.committed, next.clone());
                self.undo_stack.push(current);
                *scene = next;
                true
            }
            None => false,
        }
    }

    pub fn can_undo(&self) -> bool {
        !self.undo_stack.is_empty()
    }

    pub fn can_redo(&self) -> bool {
        !self.redo_stack.is_empty()
    }
}