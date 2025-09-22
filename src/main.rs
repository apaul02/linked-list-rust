use std::{cell::RefCell, rc::Rc};
struct Node {
    data: i32,
    next: Option<Rc<RefCell<Node>>>,
}
struct SinglyLinkedList {
    head: Option<Rc<RefCell<Node>>>,
}
impl SinglyLinkedList {
    fn new(a: i32) -> SinglyLinkedList {
        let node = Node {
            data: a,
            next: Option::None,
        };
        SinglyLinkedList {
            head: Option::Some(Rc::new(RefCell::new(node))),
        }
    }
    fn pust_frt(&mut self, a: i32) {
        let node = Rc::new(RefCell::new(Node {
            data: a,
            next: self.head.take(),
        }));
        self.head = Some(node);
    }
    fn pop_frt(&mut self) -> Option<i32> {
        let node = self.head.take();
        if let Some(x) = node {
            self.head = x.borrow().next.clone();
            Some(x.borrow_mut().data)
        } else {
            println!("No next node");
            None
        }
    }
    fn print_list(&self) {
        let mut current_node = self.head.clone();
        while let Some(node) = current_node {
            print!(" {} ->", node.borrow().data);
            current_node = node.borrow().next.clone();
        }
        println!("Null");
    }
}
fn main() {
    let mut list = SinglyLinkedList::new(5);
    list.pust_frt(20);
    list.pust_frt(30);
    list.pust_frt(25);
    list.pust_frt(60);
    list.pust_frt(20);
    list.print_list();
    let a = list.pop_frt();
    if let Some(x) = a {
        println!("The popped value {x}");
    } else {
        println!("Uhhh LMAO");
    }
    list.print_list();
}
