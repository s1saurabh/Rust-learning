use std::cell::RefCell;
use std::rc::{Rc, Weak};

// Recursive type — Box gives a fixed size for the enum
#[derive(Debug)]
enum List {
    Cons(i32, Box<List>),
    Nil,
}

use List::{Cons, Nil};

fn main() {
    let list = Cons(1, Box::new(Cons(2, Box::new(Cons(3, Box::new(Nil))))));
    println!("{list:?}");

    // Rc: shared ownership (single-threaded)
    let a = Rc::new(String::from("shared"));
    let b = Rc::clone(&a);
    println!("count after clone: {}", Rc::strong_count(&a));
    println!("{a} / {b}");

    // RefCell: runtime borrow checking — interior mutability
    let data = RefCell::new(vec![1, 2, 3]);
    {
        let mut borrowed = data.borrow_mut();
        borrowed.push(4);
    } // mutable borrow ends
    println!("{:?}", data.borrow());

    // Weak breaks cycles — parent/child sketch
    #[derive(Debug)]
    struct Node {
        value: i32,
        parent: RefCell<Weak<Node>>,
        children: RefCell<Vec<Rc<Node>>>,
    }

    let leaf = Rc::new(Node {
        value: 3,
        parent: RefCell::new(Weak::new()),
        children: RefCell::new(vec![]),
    });

    let branch = Rc::new(Node {
        value: 5,
        parent: RefCell::new(Weak::new()),
        children: RefCell::new(vec![Rc::clone(&leaf)]),
    });

    *leaf.parent.borrow_mut() = Rc::downgrade(&branch);
    println!(
        "leaf parent value: {:?}",
        leaf.parent.borrow().upgrade().map(|n| n.value)
    );
}
