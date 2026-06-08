// use std::io

use std::collections::VecDeque;
#[derive(Debug)]
struct Memory{
    content: String
}
struct Agent{
    name : String,
    mem: Memory
}
#[derive(Clone)]
struct Tree<T> where T: Clone{
    val: T,
    id: u32,
    leftnode: Option<Box<Tree<T>>>,
    rightnode: Option<Box<Tree<T>>>

}

// Struct Node<T>;
impl<T: std::clone::Clone + std::fmt::Display> Tree<T>{
    fn new(val: T) -> Self{
        Self{
            val: val,
            id: 0,
            leftnode: None,
            rightnode: None
        }
    }

    // insert a document between the two ids.
    // requires that the two be next to each other
    fn insert(&mut self, id1: u32, id2: u32, doc: T, newid: u32){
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

    fn print(&self){
        //root:     x
        let mut depth = 0;
        let mut nodes_deque: VecDeque<Box<Tree<T>>> = VecDeque::new(); //tree nodes

        nodes_deque.push_back(Box::new(self.clone()));
        while !nodes_deque.is_empty(){
            let current_node = nodes_deque.pop_front().unwrap();

            //print the current val
            println!("val: {}", (*current_node).val);
            //push in childs
            if let Some(leftnode) = current_node.leftnode{
                println!("leftnode: {}", (*leftnode).val);
                nodes_deque.push_back(leftnode);
            } else {
                println!("leftnode: None")
            }
            if let Some(rightnode) = current_node.rightnode{
                println!("rightnode: {}", (*rightnode).val);
                nodes_deque.push_back(rightnode);
            } else {
                println!("rightnode: None")
            }


            depth += 1;
            println!("dept = {}", depth);


        }

    }
}

impl Memory{
    fn new(content: &str) -> Self{
        Self{
            content: content.to_string()
        }
    }
    // fn from(filename: &str) -> Self{
    //     Self{
    //         content: io::FileReader
    //     }
    // }
    fn print(&self){
        println!("{}", self.content)
    }
    fn append_str(&mut self, _str: &str){
        self.content.push_str(_str)

    }
    
}

impl Agent{
    fn new(_s: &str) -> Self{
        Self {name: _s.to_string(), mem: Memory::new("abc")}
    }
    fn print(&self){
        println!("name: {}, mem: {:?}", self.name, self.mem)
    }
}
fn create_agent() -> Agent{
    Agent::new("abc")
}
fn main() {
    // llm agent
    println!("Hello, world!");
    let ag = create_agent();
    let _tree : Tree<i32> = Tree{
        val: 0i32,
        id: 0,
        leftnode: Some(Box::new(Tree{
            val: 2i32,
            id: 1,
            leftnode: None,
            rightnode: None
        })),
        rightnode: None
    };
    // println!("{}", _tree.val);
    _tree.print();

    ag.print();
}
