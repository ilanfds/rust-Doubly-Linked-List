use std::rc::{Rc,Weak};
use std::cell::RefCell;

type Link = Option<Rc<RefCell<NodeDL>>>;
type WeakLink = Option<Weak<RefCell<NodeDL>>>;

pub struct NodeDL{
    prev: WeakLink,
    value: String,
    next: Link
}


impl NodeDL{

    pub fn new(value: String)  -> Self{
        Self{
            prev : None,
            value : value,
            next: None,
        }
    }
}

pub struct DoubleLinkedList{
    head: Link,
    tail: WeakLink,
    len: usize
}


impl DoubleLinkedList {

    pub fn new()  -> Self{
        Self{head: None, tail: None, len:0}
    }


    pub fn push_back(&mut self, value: String){
        let new_node = Rc::new(
                RefCell::new(NodeDL{
                    prev:None,
                    value:value,
                    next:None
                })
            );

        match self.tail.take() {
            Some(old_tail_weak) => {
                if let Some(old_tail) = old_tail_weak.upgrade(){
                    old_tail.borrow_mut().next = Some(Rc::clone(&new_node));
                    new_node.borrow_mut().prev = Some(Rc::downgrade(&old_tail));
                }
            }
            None => {
                self.head = Some(Rc::clone(&new_node));
            }

        }
        self.tail = Some(Rc::downgrade(&new_node));
        self.len += 1;
    }

    pub fn push_front(&mut self, value:String){
        let new_node = Rc::new(
            RefCell::new(NodeDL{
                prev: None,
                value:value,
                next:None
            })
        );

        match self.head.take(){
            Some(old_head) => {
                old_head.borrow_mut().prev = Some(Rc::downgrade(&new_node));
                new_node.borrow_mut().next = Some(Rc::clone(&old_head));
            }
            None => {
                self.tail = Some(Rc::downgrade(&new_node));
            }
        }
        self.head = Some(Rc::clone(&new_node));
        self.len += 1;
    }


    pub fn find(&self, value: String) -> Option<Rc<RefCell<NodeDL>>>{
        let mut current = self.head.clone();

        while let Some(node) = current {
            if node.borrow().value == value{
                return Some(node);
            }
            current = node.borrow().next.clone();
        }
        None
    }


    pub fn delete(&mut self, value: String) {

        if let Some(node) = self.find(value).clone() {
            let prev = node.borrow().prev.clone();
            let next = node.borrow().next.clone();

            match &next{
                Some(next_rc) => {
                    next_rc.borrow_mut().prev = prev.clone(); 
                }
                None => {
                    self.tail = prev.clone();
                }
            }
            
            match prev{
                Some(prev_weak) => {
                    if let Some(prev_rc) = prev_weak.upgrade() {
                        prev_rc.borrow_mut().next = next.clone();
                    }
                }
                None => {
                    self.head = next.clone();
                }
            }
        
            self.len -= 1;
        }
    }
}


fn main() {
    let mut double_linked_list = DoubleLinkedList::new();
    let test1 = String::from("test1");
    let test2 = String::from("test2");

    double_linked_list.push_back(test1);
    double_linked_list.push_front(test2);
    double_linked_list.delete(String::from("test2"));
}
