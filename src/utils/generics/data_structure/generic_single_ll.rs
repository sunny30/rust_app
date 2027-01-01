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
