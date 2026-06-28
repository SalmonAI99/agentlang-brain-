// use std::io

// use std::array;
// use std::rc::Rc;
// use std::cell::RefCell;
use std::sync::Arc;
use std::sync::mpsc;
use std::thread;
use std::borrow::Borrow;
use std::fs;
mod tree;
use std::collections::HashMap;
pub use AgentLang::tn::{ThoughtNode, Link, TimeStamp, LinkType};
use AgentLang::Generator;
use AgentLang::brain::Brain;

pub use tree::Tree;
// #[derive(Debug)]
struct Memory{
    content: String,
    thought_tree: Tree<ThoughtNode>
}



struct Agent{
    name : String, 
    mem: Memory,
    generators: Vec<Generator>, // inner core for the agent, use rig::modelList
    role: String // the role of the agent.
}

//the environment for ground truth finding
#[derive(Debug, Clone)]
struct Environment{
    changable: bool, //if the environment is changable
    spec: String, //the spec for how to operate
}

pub trait Summary {
    fn summarize() -> String;
}
pub trait Document {
    fn to_doc() ;
}





//ToT memory structure
impl Memory {
    fn new(content: &str, tn: &ThoughtNode) -> Self {
        Self {
            content: content.to_string(),
            thought_tree: Tree::new(tn.clone())
        }
    }
    // fn from(filename: &str) -> Self{
    //     Self{
    //         content: io::FileReader
    //     }
    // }
    fn print(&self){
        println!("{}", self.content);
        self.thought_tree.print();
    }
    async fn append_str(&mut self, _str: &str) ->  Option<String> {
        self.content.push_str(_str);
        Some(self.content.clone())
    }
}




impl Agent{
    fn new(_s: &str, role: &str) -> Self{
        Self {  name: _s.to_string(), 
                mem: Memory::new("abc", &ThoughtNode::new("what is the man", 0)), 
                generators: vec!(Generator::new()),
                role: role.to_string()
            }
        }
    fn print(&self){
        println!("name: {}, generators: {:?}, role: {}", self.name, self.generators, self.role);
        println!("---- agent memory ----");
        self.mem.print();
        println!("---- agent memory ----");
    }
    //solve for a question
    fn solve_for(question: &str){}
    fn change_name(&mut self, name: &str){self.name = name.to_string();}
    }
    
fn main() {
    // llm agent
    // let mut ag = Agent::new("abc", "code debugger");
    // let result = ag.generators[0].generate("question");
    // let async_fun_ret = async_fun();
    // let _mut_ref = &mut ag;
    // let refc = RefCell::new(_mut_ref);
    // refc.borrow_mut().change_name("cc");
    // println!("result: {result}");
    // ag.print();
    // let b = Brain::new("abc", "abc");
    // let tx = b.init();
    // let arc_tn = Arc::new(ThoughtNode::new("question", 9));
    // tx.send(BrainChannelMSG::BrainCellCreateMSG {id: 9, tn: arc_tn}).unwrap();
    // let (tx_tn, rx_tn) = mpsc::channel::<Arc<ThoughtNode>>();
    // tx.send(BrainChannelMSG::BrainCellGetMSG {id: 9, tx: tx_tn}).unwrap();
    // println!("received: {}", rx_tn.recv().unwrap());
    // let mut tn = ThoughtNode::new("question", 9);
    // println!("tn: {:?}", tn);

    // let tn_res = tn.invoke(None, "context".to_string(), &mut vec!(1 as u32, 2, 3, 4, 5, 6, 7), 2, Generator{model: "[model]".to_string()});
    // println!("result: {:?}", tn_res.unwrap());
    // println!("tn: {:?}", tn);
    // use AgentLang::myfs::cat;
    // use std::io::Write;
    // println!("cat -> {}", cat());
    // for entry in fs::read_dir(".").unwrap() {
    //     let dir = entry.unwrap();
    //     println!("{:?}", dir.path());
    // }
    // // fs::create_dir("./some").unwrap();
    // let mut f = fs::File::create(r"C:\AlgoNotes\foo.md").unwrap();
    // f.write_all("# abc\n### cd\n [[#abc]]".as_bytes()).unwrap();
}

#[cfg(test)]
mod tests{
    use crate::Tree;
    // #[test]
    // fn init_tree_and_print(){
    //     println!("Hello, world!");
    //     let _tree : Tree<&str> = Tree{
    //         val: "abc",
    //         id: 0,
    //         leftnode: Some(Box::new(Tree{
    //             val: "a",
    //             id: 1,
    //             leftnode: None,
    //             rightnode: None
    //         })),
    //         rightnode: None
    //     };
    //     println!("{}", _tree.val);
    //     assert_eq!(_tree.val, "abc");
    //     assert_eq!(_tree.leftnode.clone().unwrap().val, "a");
    //     _tree.print();

    // }
    use AgentLang::myfs::cat;
    #[test]
    fn test_cat(){
        let ret = cat();
        assert_eq!(ret, "");
    }

    
    #[test]
    
    fn test_get_mut(){
        use std::sync::Arc;
        struct Test_Node {
            to: Arc<Vec<Arc<Test_Node>>>,
            state: u32
        }

        let mut node_0 = Test_Node {to: Arc::new(vec!()), state: 0};
        let mut node_0_arc = Arc::new(node_0);
        let mut node_1 = Test_Node {to: Arc::new(vec![Arc::clone(&node_0_arc)]), state: 0};
        let mut node_1_arc = Arc::new(node_1);
        let node_2 = Test_Node {to: Arc::new(vec![Arc::clone(&node_1_arc)]), state: 0};
        assert!(Arc::get_mut(&mut node_0_arc).is_none());
        // assert!(!Arc::get_mut(&mut node_0_arc.to).is_none());
    }
    
}
