// use std::io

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

impl<T: std::clone::Clone> Tree<T>{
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
        let root; 
        loop{
            if *root == id1 {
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
                
            }

        }// loop

        
    }// insert

    fn print(&self){
        for 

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
    let tree = Tree::new(2);
    ag.print()
}
