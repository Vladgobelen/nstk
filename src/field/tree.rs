//! Дерево поля: добавление, удаление и доступ к детям.

use super::Field;

impl Field {
    pub fn add_child(&mut self, mut child: Field) -> usize {
        if child.x11.is_none() && self.x11.is_some() {
            child.x11 = self.x11.clone();
        }
        self.children.push(Box::new(child));
        self.dirty = true;
        self.children.len() - 1
    }

    pub fn add_child_boxed(&mut self, mut child: Box<Field>) -> usize {
        if child.x11.is_none() && self.x11.is_some() {
            child.x11 = self.x11.clone();
        }
        self.children.push(child);
        self.dirty = true;
        self.children.len() - 1
    }

    pub fn remove_child(&mut self, index: usize) -> Option<Field> {
        if index < self.children.len() {
            self.dirty = true;
            Some(*self.children.remove(index))
        } else {
            None
        }
    }

    pub fn remove_child_boxed(&mut self, index: usize) -> Option<Box<Field>> {
        if index < self.children.len() {
            self.dirty = true;
            Some(self.children.remove(index))
        } else {
            None
        }
    }

    pub fn child(&self, index: usize) -> Option<&Field> {
        self.children.get(index).map(|b| b.as_ref())
    }

    pub fn child_mut(&mut self, index: usize) -> Option<&mut Field> {
        self.children.get_mut(index).map(|b| b.as_mut())
    }

    pub fn child_count(&self) -> usize {
        self.children.len()
    }

    pub fn children(&self) -> impl Iterator<Item = &Field> {
        self.children.iter().map(|b| b.as_ref())
    }

    pub fn children_mut(&mut self) -> impl Iterator<Item = &mut Field> {
        self.children.iter_mut().map(|b| b.as_mut())
    }

    pub fn find_child<F>(&self, pred: F) -> Option<&Field>
    where
        F: Fn(&Field) -> bool,
    {
        self.children.iter().map(|b| b.as_ref()).find(|c| pred(c))
    }

    pub fn find_child_index<F>(&self, pred: F) -> Option<usize>
    where
        F: Fn(&Field) -> bool,
    {
        self.children.iter().position(|b| pred(b.as_ref()))
    }

    pub fn clear_children(&mut self) {
        if !self.children.is_empty() {
            self.children.clear();
            self.dirty = true;
        }
    }

    /// Индексы детей от верхнего слоя к нижнему (для hit-test и событий).
    pub(crate) fn children_by_layer_desc(&self) -> Vec<usize> {
        let mut order: Vec<usize> = (0..self.children.len()).collect();
        order.sort_by(|&a, &b| {
            let la = self.children[a].layer;
            let lb = self.children[b].layer;
            lb.cmp(&la).then(b.cmp(&a))
        });
        order
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn field(x: i32, y: i32, w: i32, h: i32) -> Field {
        Field::new(x, y, w, h)
    }

    #[test]
    fn add_child_returns_index() {
        let mut parent = field(0, 0, 100, 100);
        let child = field(10, 10, 20, 20);
        let idx = parent.add_child(child);
        assert_eq!(idx, 0);
        assert_eq!(parent.child_count(), 1);
    }

    #[test]
    fn add_child_sets_dirty() {
        let mut parent = field(0, 0, 100, 100);
        parent.dirty = false;
        parent.add_child(field(10, 10, 20, 20));
        assert!(parent.dirty);
    }

    #[test]
    fn add_child_does_not_change_layer() {
        let mut parent = field(0, 0, 100, 100);
        let mut child = field(10, 10, 20, 20);
        child.set_layer(2);
        parent.add_child(child);
        assert_eq!(parent.child(0).unwrap().layer(), 2);
    }

    #[test]
    fn remove_child_returns_field() {
        let mut parent = field(0, 0, 100, 100);
        parent.add_child(field(10, 10, 20, 20));
        let removed = parent.remove_child(0);
        assert!(removed.is_some());
        assert_eq!(parent.child_count(), 0);
    }

    #[test]
    fn remove_child_sets_dirty() {
        let mut parent = field(0, 0, 100, 100);
        parent.add_child(field(10, 10, 20, 20));
        parent.dirty = false;
        parent.remove_child(0);
        assert!(parent.dirty);
    }

    #[test]
    fn remove_child_out_of_range_returns_none() {
        let mut parent = field(0, 0, 100, 100);
        assert!(parent.remove_child(0).is_none());
        parent.add_child(field(10, 10, 20, 20));
        assert!(parent.remove_child(5).is_none());
    }

    #[test]
    fn remove_child_does_not_set_dirty_on_failure() {
        let mut parent = field(0, 0, 100, 100);
        parent.dirty = false;
        let _ = parent.remove_child(0);
        assert!(!parent.dirty);
    }

    #[test]
    fn add_child_boxed_works() {
        let mut parent = field(0, 0, 100, 100);
        let child = Box::new(field(10, 10, 20, 20));
        let idx = parent.add_child_boxed(child);
        assert_eq!(idx, 0);
        assert_eq!(parent.child_count(), 1);
    }

    #[test]
    fn remove_child_boxed_works() {
        let mut parent = field(0, 0, 100, 100);
        parent.add_child(field(10, 10, 20, 20));
        let removed = parent.remove_child_boxed(0);
        assert!(removed.is_some());
        assert_eq!(parent.child_count(), 0);
    }

    #[test]
    fn move_child_between_parents() {
        let mut a = field(0, 0, 100, 100);
        let mut b = field(0, 0, 100, 100);
        a.add_child(field(10, 10, 20, 20));

        let child = a.remove_child_boxed(0).unwrap();
        b.add_child_boxed(child);

        assert_eq!(a.child_count(), 0);
        assert_eq!(b.child_count(), 1);
    }

    #[test]
    fn child_and_child_mut() {
        let mut parent = field(0, 0, 100, 100);
        parent.add_child(field(10, 10, 20, 20));

        let c = parent.child(0).unwrap();
        assert_eq!((c.x, c.y, c.w, c.h), (10, 10, 20, 20));

        let c_mut = parent.child_mut(0).unwrap();
        c_mut.set_layer(2);
        assert_eq!(parent.child(0).unwrap().layer(), 2);
    }

    #[test]
    fn child_out_of_range() {
        let mut parent = field(0, 0, 100, 100);
        assert!(parent.child(0).is_none());
        assert!(parent.child_mut(0).is_none());
    }

    #[test]
    fn children_iterator() {
        let mut parent = field(0, 0, 100, 100);
        parent.add_child(field(1, 1, 10, 10));
        parent.add_child(field(2, 2, 10, 10));
        let xs: Vec<i32> = parent.children().map(|c| c.x).collect();
        assert_eq!(xs, vec![1, 2]);
    }

    #[test]
    fn children_mut_iterator() {
        let mut parent = field(0, 0, 100, 100);
        parent.add_child(field(0, 0, 10, 10));
        parent.add_child(field(0, 0, 10, 10));
        for (i, child) in parent.children_mut().enumerate() {
            child.set_layer(i as u8 + 1);
        }
        assert_eq!(parent.child(0).unwrap().layer(), 1);
        assert_eq!(parent.child(1).unwrap().layer(), 2);
    }

    #[test]
    fn find_child_by_predicate() {
        let mut parent = field(0, 0, 100, 100);
        parent.add_child(field(0, 0, 10, 10));
        parent.add_child(field(50, 50, 10, 10));

        let found = parent.find_child(|c| c.x == 50);
        assert!(found.is_some());
        assert_eq!(found.unwrap().x, 50);

        let idx = parent.find_child_index(|c| c.x == 50);
        assert_eq!(idx, Some(1));
    }

    #[test]
    fn clear_children_sets_dirty() {
        let mut parent = field(0, 0, 100, 100);
        parent.add_child(field(0, 0, 10, 10));
        parent.dirty = false;
        parent.clear_children();
        assert!(parent.dirty);
        assert_eq!(parent.child_count(), 0);
    }

    #[test]
    fn clear_children_empty_no_dirty() {
        let mut parent = field(0, 0, 100, 100);
        parent.dirty = false;
        parent.clear_children();
        assert!(!parent.dirty);
    }

    #[test]
    fn add_child_does_not_propagate_dirty() {
        let mut parent = field(0, 0, 100, 100);
        let mut child = field(10, 10, 20, 20);
        child.clear_dirty();
        assert!(!child.dirty);

        parent.add_child(child);
        assert!(parent.dirty);
    }

    #[test]
    fn remove_child_does_not_propagate_dirty() {
        let mut parent = field(0, 0, 100, 100);
        let mut child = field(10, 10, 20, 20);
        child.clear_dirty();
        parent.add_child(child);
        parent.dirty = false;

        let removed = parent.remove_child(0).unwrap();
        assert!(!removed.dirty);
        assert!(parent.dirty);
    }
}
