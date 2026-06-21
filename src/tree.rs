
use std::collections::VecDeque;

#[derive(Clone)]
pub struct Tree<T> where T: Clone{
    val: T,
    id: u32,
    leftnode: Option<Box<Tree<T>>>,
    rightnode: Option<Box<Tree<T>>>

}

impl<T: std::clone::Clone + std::fmt::Display> Tree<T>{
    pub fn new(val: T) -> Self{
        Self{
            val: val,
            id: 0,
            leftnode: None,
            rightnode: None
        }
    }

    // insert a document between the two ids.
    // requires that the two be next to each other
    pub fn insert(&mut self, id1: u32, id2: u32, doc: T, newid: u32){
        let mut nodes : Vec<Box<Tree<T>>> = vec![Box::new((*self).clone())];
        loop{
            if nodes.len() == 0 {break;}
            let node = nodes.pop().unwrap();
            if node.id == id1 {
                if let Some(leftnode) = &self.leftnode && leftnode.id == id2 {
                    // insert on left
                    let left = self.leftnode.as_ref().unwrap().clone();
                    self.leftnode = Some(Box::new(Tree{
                        val: doc.clone(),
                        id: newid,
                        leftnode: Some(left),
                        rightnode: None
                    }))
                } else {
                    if let Some(rightnode) = &self.rightnode && rightnode.id == id2 {
                    let right = self.rightnode.as_ref().unwrap().clone();
                    self.rightnode = Some(Box::new(Tree{
                        val: doc.clone(),
                        id: newid,
                        rightnode: Some(right),
                        leftnode: None
                    }))
                    }
                    
                }
            } else {
                if let Some(left) = node.leftnode {
                    nodes.push(left)
                } 
                if let Some(right) = node.rightnode {
                    nodes.push(right)
                }
            }

        }// loop
    }// insert

    pub fn print(&self){
        //root:     x
        let mut depth = 0;
        let mut nodes_deque: VecDeque<Box<Tree<T>>> = VecDeque::new(); //tree nodes

        nodes_deque.push_back(Box::new(self.clone()));
        while !nodes_deque.is_empty(){
            let current_node = nodes_deque.pop_front().unwrap();
            let mut spaces = " ".to_string();
            for i in 0..depth*2 {
                spaces.push_str(" ")
            }
            //print the current val
            println!("{}val: {}", spaces, (*current_node).val);
            //push in childs + print
            println!("dept = {}", depth);
            
            if let Some(leftnode) = current_node.leftnode{
                println!("{}leftnode:  ({}, {})", spaces, (*leftnode).val, (*leftnode).id);
                nodes_deque.push_back(leftnode);
            } else {
                println!("leftnode: None")
            }
            if let Some(rightnode) = current_node.rightnode{
                println!("rightnode: ({}, {})", (*rightnode).val, (*rightnode).id);
                nodes_deque.push_back(rightnode);
            } else {
                println!("rightnode: None")
            }
            depth += 1;
        }

    }
}

#[cfg(test)]
mod tests{
    use crate::Tree;
    #[test]
    fn init_tree_and_print(){
        println!("Hello, world!");
        let _tree : Tree<&str> = Tree{
            val: "abc",
            id: 0,
            leftnode: Some(Box::new(Tree{
                val: "a",
                id: 1,
                leftnode: None,
                rightnode: None
            })),
            rightnode: None
        };
        println!("{}", _tree.val);
        assert_eq!(_tree.val, "abc");
        assert_eq!(_tree.leftnode.clone().unwrap().val, "a");
        _tree.print();

    }
}