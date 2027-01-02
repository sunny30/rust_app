use std::{cell::RefCell, rc::Rc};

trait TreeNode {
    fn describe(&self) -> String;
    fn set_value(&mut self, value: i32);
}

struct Leaf(i32);

impl TreeNode for Leaf {
    fn describe(&self) -> String {
        format!("leaf {}", self.0)
    }

    fn set_value(&mut self, value: i32) {
        self.0 = value;
    }
}

struct Branch {
    name: &'static str,
    value: i32,
}

impl TreeNode for Branch {
    fn describe(&self) -> String {
        format!("branch {} = {}", self.name, self.value)
    }

    fn set_value(&mut self, value: i32) {
        self.value = value;
    }
}

type NodeRef<T> = Rc<RefCell<ListNode<T>>>;
type Link<T> = Option<NodeRef<T>>;

struct ListNode<T: TreeNode + ?Sized> {
    data: Box<T>,
    next: Link<T>,
}

struct LinkedList<T: TreeNode + ?Sized> {
    head: Link<T>,
    tail: Link<T>,
}

impl<T: TreeNode + ?Sized> LinkedList<T> {
    fn new() -> Self {
        Self {
            head: None,
            tail: None,
        }
    }

    fn front(&self) -> Link<T> {
        self.head.clone()
    }

    fn back(&self) -> Link<T> {
        self.tail.clone()
    }

    fn push_front(&mut self, data: Box<T>) -> NodeRef<T> {
        let node = Rc::new(RefCell::new(ListNode {
            data,
            next: self.head.take(),
        }));

        if self.tail.is_none() {
            self.tail = Some(Rc::clone(&node));
        }
        self.head = Some(Rc::clone(&node));
        node
    }

    fn push_rear(&mut self, data: Box<T>) -> NodeRef<T> {
        let node = Rc::new(RefCell::new(ListNode { data, next: None }));

        if let Some(tail) = &self.tail {
            tail.borrow_mut().next = Some(Rc::clone(&node));
        } else {
            self.head = Some(Rc::clone(&node));
        }
        self.tail = Some(Rc::clone(&node));
        node
    }

    fn delete_at(&mut self, index: usize) -> Link<T> {
        let mut current = self.head.clone()?;
        let mut previous = None;

        for _ in 0..index {
            let next = current.borrow().next.clone()?;
            previous = Some(current);
            current = next;
        }

        let mut removed = current.borrow_mut();
        let was_tail = removed.next.is_none();

        if let Some(previous) = &previous {
            let mut previous = previous.borrow_mut();
            previous.next = removed.next.take();
        } else {
            self.head = removed.next.take();
        }

        if was_tail {
            self.tail = previous;
        }

        drop(removed);
        Some(current)
    }
}



#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mutates_and_deletes_a_trait_object() {
        let mut list: LinkedList<dyn TreeNode> = LinkedList::new();
        let branch = list.push_rear(Box::new(Branch {
            name: "root",
            value: 20,
        }));
        list.push_front(Box::new(Leaf(10)));
        list.push_rear(Box::new(Leaf(30)));

        branch.borrow_mut().data.set_value(42);

        let removed = list.delete_at(1).unwrap();
        assert!(Rc::ptr_eq(&branch, &removed));
        assert_eq!(removed.borrow().data.describe(), "branch root = 42");
        assert!(removed.borrow().next.is_none());

        let head = list.front().unwrap();
        let tail = list.back().unwrap();
        assert_eq!(head.borrow().data.describe(), "leaf 10");
        assert_eq!(tail.borrow().data.describe(), "leaf 30");
        assert!(Rc::ptr_eq(head.borrow().next.as_ref().unwrap(), &tail));
    }

    #[test]
    fn updates_head_and_tail_after_deletion() {
        let mut list: LinkedList<Leaf> = LinkedList::new();
        list.push_front(Box::new(Leaf(10)));
        let middle = list.push_rear(Box::new(Leaf(20)));
        list.push_rear(Box::new(Leaf(30)));

        assert_eq!(list.delete_at(2).unwrap().borrow().data.0, 30);
        assert!(Rc::ptr_eq(&middle, &list.back().unwrap()));

        assert_eq!(list.delete_at(0).unwrap().borrow().data.0, 10);
        assert!(Rc::ptr_eq(&middle, &list.front().unwrap()));

        assert!(Rc::ptr_eq(&middle, &list.delete_at(0).unwrap()));
        assert!(list.front().is_none());
        assert!(list.back().is_none());

        let only = list.push_rear(Box::new(Leaf(40)));
        assert!(Rc::ptr_eq(&only, &list.front().unwrap()));
        assert!(Rc::ptr_eq(&only, &list.back().unwrap()));
    }

    #[test]
    fn returns_none_for_out_of_bounds_indexes() {
        let mut list: LinkedList<Leaf> = LinkedList::new();
        assert!(list.delete_at(0).is_none());

        let only = list.push_rear(Box::new(Leaf(10)));
        assert!(list.delete_at(1).is_none());
        assert!(Rc::ptr_eq(&only, &list.front().unwrap()));
        assert!(Rc::ptr_eq(&only, &list.back().unwrap()));
    }
}