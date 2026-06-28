// use std::io

use std::array;
use std::rc::Rc;
use std::cell::RefCell;
use std::sync::Arc;
use std::sync::mpsc;
use std::thread;
use std::borrow::Borrow;
use std::fs;
mod tree;
use std::collections::HashMap;


enum Identifier {
    Entities(Vec<String>),
    Tags(Vec<String>)
}

#[derive(Debug, Clone)]
enum LinkType {
    Causal {reason: String},
    Semantic {score: f32} //similarity score
}

#[derive(Debug, Clone)]
struct TimeStamp {
    time: u32
}
#[derive(Debug, Clone)]
struct Link {
    src: Arc<ThoughtNode>,
    des: Arc<ThoughtNode>,
    time_stamp: TimeStamp,
    // weight: f32,
    ltype: LinkType
}
#[derive(Debug, Clone)]
struct Paragraph {
    pid: String,
    content: String,
    evidence: Vec<Arc<Paragraph>>
}
#[derive(Debug, Clone)]
struct Context {
    paragraphs: Vec<Paragraph>,
    inverse_token_map: HashMap<String, u32>,
    embedding: Vec<f32>
}


struct Brain {
    time_stamp: String,
    owner: String,
    ch_tx: mpsc::Sender<BrainChannelMSG>
}
struct BrainImpl {
    new_node_id: u32,
    nodes: HashMap<u32, Arc<ThoughtNode>>
}
 
enum BrainChannelMSG {
    BrainCellCreateMSG { id: u32, tn: Arc<ThoughtNode> },
    BrainCellGetMSG { id: u32, tx: mpsc::Sender<Arc<ThoughtNode>> },
    BrainCellAllocMSG { num: u32, tx: mpsc::Sender<Vec<u32>> },
    BrainCellNeighber {id: u32, hop: u32, tx: mpsc::Sender<Vec<Link>>}

}
impl Brain {
    fn build(time_stamp: &str, owner: &str) -> Self{

        println!("brain build called");
        let (tx, rx) = mpsc::channel::<BrainChannelMSG>();
        let mut brain_impl = BrainImpl {new_node_id: 0, nodes: HashMap::new()};
        thread::spawn(move || {
            loop{
                match rx.recv().unwrap() {
                    BrainChannelMSG::BrainCellCreateMSG {id, tn} => {
                        brain_impl.nodes.insert(id, tn);
                    },
                    BrainChannelMSG::BrainCellGetMSG {id, tx} => {
                        tx.send(brain_impl.nodes.get(&id).expect("should have this").clone()).unwrap();
                    }
                    BrainChannelMSG::BrainCellAllocMSG {num, tx} => {
                        let mut ids = vec!();
                        for i in brain_impl.new_node_id..brain_impl.new_node_id+num {
                            ids.push(i);
                        }
                        tx.send(ids);
                        brain_impl.new_node_id += num;
                    },
                    BrainChannelMSG::BrainCellNeighber {id, hop, tx} => {
                        //get the nb within hop hop
                        assert!(hop == 1, "hop is not 1: {}", hop);
                        tx.send(brain_impl.nodes.get(&id).unwrap().links.clone());
                    }
                }
            }
        });
        Self {
            time_stamp: time_stamp.to_owned(),
            owner: owner.to_owned(),
            ch_tx: tx
        }
    }
    fn save(&self, tn: ThoughtNode) {
        self.ch_tx.send(BrainChannelMSG::BrainCellCreateMSG {id: tn.id, tn: Arc::new(tn)}).unwrap();
    }

    fn get(&self, id: u32) -> Arc<ThoughtNode> {
        let (tx_tn, rx_tn) = mpsc::channel::<Arc<ThoughtNode>>();
        self.ch_tx.send(BrainChannelMSG::BrainCellGetMSG {id: id, tx: tx_tn}).unwrap();
        rx_tn.recv().unwrap()
    }
    fn alloc(&self, num: u32) -> Vec<u32> {
        let (tx, rx) = mpsc::channel::<Vec<u32>>();
        self.ch_tx.send(BrainChannelMSG::BrainCellAllocMSG {num, tx}).unwrap();
        rx.recv().unwrap()
    }
    fn get_neighber(&self, id: u32, hop: u32) -> Vec<Link> {
        let (tx, rx) = mpsc::channel::<Vec<Link>>();
        self.ch_tx.send(BrainChannelMSG::BrainCellNeighber {id, hop, tx}).unwrap();
        rx.recv().unwrap()


    }
}
pub use tree::Tree;
// #[derive(Debug)]
struct Memory{
    content: String,
    thought_tree: Tree<ThoughtNode>
}

#[derive(Debug, Clone)]
pub struct Generator{
    model: String,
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

// the model invocation, a pure generation cycle
// #[derive(Debug, Clone)]
// enum Invocation{
//     Question {model: String, Context: Vec<u32>, question: String},
//     Thinking {model: String, env: Environment, Context: Vec<u32>, thought: String},
//     Reflection {model: String, Context: Vec<u32>, decision: String}
// }

// impl Invocation{
//     fn invoke(){

//     }
// }
#[derive(Debug, Clone)]
enum ThoughtNodeStatus{
    Complete{result: Option<ThoughtResult>},
    Ongoing,
    Error{err_msg: String},
}
pub trait Summary {
    fn summarize() -> String;
}
pub trait Document {
    fn to_doc() ;
}
// base node in the "brain"
#[derive(Debug, Clone)]
struct ThoughtNode{
    context: Context, //the context for this thought node, basically the input for generation
    // invocation: Invocation, //out dated
    status: ThoughtNodeStatus, // The status of this thought node
    //todo: differentiate different relationships, now only causal
    // to: Vec<Arc<ThoughtNode>>, // the causal link of generation
    // from: Vec<Arc<ThoughtNode>>, // the context
    id: u32, // the unique id for each thoughtnode
    modification_timestamp: TimeStamp,
    links: Vec<Link>,

    // identifier: Identifier,
    // env: Environment
}


// the "thought tree"
struct ThoughtProcess {
    base_question: String,
    // thought_tree: Tree<Rc<ThoughtNode>>,
    root: u32,
    save_nodes: bool
}
// Thoughtnode display method
impl std::fmt::Display for ThoughtNode{
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result{
        let status = match self.status{
            ThoughtNodeStatus::Complete{..} => "COMPLETE".to_string(),
            ThoughtNodeStatus::Error{..} => "ERROR".to_string(),
            ThoughtNodeStatus::Ongoing{..} => "ONGOING".to_string(),
        };
        write!(f, "context: {}, id: {}, status: {}", self.context, self.id, status)
    }
}
impl std::fmt::Display for Context{
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result{
        let concat = self.paragraphs.iter().fold(String::new(), |acc, x| acc + &x.content);
        write!(f, "{}", concat)
    }
}

#[derive(Debug, Clone)]
struct ThoughtResult {
    answer: String
}

#[derive(Debug)]
struct ThoughtError {
    err_msg: String
}
impl ThoughtNode {
    fn new(question: &str, id: u32) -> Self {
        // let invocation = Invocation::Question { model: "[model]".to_string(), Context: vec!(0), question: question.to_string() };
        Self {
            // invocation: invocation.clone(),
            context: Context {
                paragraphs: vec!(),
                inverse_token_map: HashMap::new(),
                embedding: vec!()
            },
            // to: vec!(),
            // from: vec!(),
            status: ThoughtNodeStatus::Ongoing,
            id: id,
            modification_timestamp: TimeStamp{time: 0},
            links: vec!(),
        }
    }
    //todo: should use async
    //todo: each thought nodes should have its own way of generation
    fn invoke(  &mut self,
                thought_process: Option<&ThoughtProcess>, 
                context: String, 
                new_nodes_ids: &mut Vec<u32>, 
                step: u32,
                generator: Generator
            ) -> Result<ThoughtResult, ThoughtError> {
        let thinking_result = generator.generate(&("think".to_owned() + &context));
        let reflect = generator.generate(&("reflect".to_owned() + thinking_result));
        if !(reflect == "proceed") && !(step == 0) {
            let mut questions: Vec<&str> = vec!("q1", "q2", "q3");
            let mut result: Vec<ThoughtResult> = vec!();
            for i in 0..(new_nodes_ids.len() as u32 / step - 1) { 
                if questions.is_empty() { continue; }
                let id = new_nodes_ids.pop().unwrap();
                let question = questions.pop().unwrap();
                // instantiate new nodes
                // self.to.push(Arc::new(ThoughtNode::new(question, id)));
                self.links.push(Link{ 
                                    src: Arc::new(self.clone()), 
                                    des: Arc::new(ThoughtNode::new(question, id)),
                                    time_stamp: TimeStamp{time: 2},
                                    ltype: LinkType::Causal {reason: "generation for question".to_owned()}
                                    });
                let len = self.links.len();
                result.push(Arc::get_mut(&mut self.links[len-1].des).unwrap().invoke(thought_process, context.clone() + reflect.clone(), new_nodes_ids, step.clone()-1, generator.clone()).unwrap());
                if let Some(thought_proc) = thought_process {
                    // thought_proc.thought_tree.add_child(self.id, ntn)
                }
            }
            //collect the results from child tn and generate the final answer
            self.status = ThoughtNodeStatus::Complete{result: Some(ThoughtResult{answer: reflect.to_string()})};
            Ok(ThoughtResult{answer: generator.generate(&result.iter()
                                                              .fold(ThoughtResult{answer: "".to_string()}, |combined: ThoughtResult, result: &ThoughtResult|
                                                                { 
                                                                    ThoughtResult {answer: combined.answer + &result.answer }
                                                                }).answer
                                                        ).to_string()})
        } else {
            // the reflection decide to stop at this point
            self.status = ThoughtNodeStatus::Complete{result: Some(ThoughtResult{answer: reflect.to_string()})};
            Ok(ThoughtResult{answer: reflect.to_string()})
        }
    }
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


impl Generator {
    fn generate(&self, prompt: &str) -> &str{
        let res =  "Generation result";
        println!("generate_log: {} -> {}",  prompt.to_owned(), res);
        res
    }
}

impl Agent{
    fn new(_s: &str, role: &str) -> Self{
        Self {  name: _s.to_string(), 
                mem: Memory::new("abc", &ThoughtNode::new("what is the man", 0)), 
                generators: vec!(Generator{model: "[model]".to_string()}),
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

    use crate::ThoughtNode;
    use crate::Brain;
    #[test]
    fn brain_build(){
        let b = Brain::build("2026/2/2", "Alex");
        let tn = ThoughtNode::new("question", 9);
        b.save(tn.clone());
        let tn_got = b.get(tn.id);
        assert_eq!(tn_got.id, tn.id);
    }
    #[test]
    fn brain_alloc(){
        let b = Brain::build("2026/2/2", "Alex");
        let ids = b.alloc(10);
        println!("{:?}", ids);
        assert_eq!(ids.len(), 10);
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
    #[test]
    fn test_brain_get_neighber() {
        use std::sync::Arc;
        use crate::Link;
        use crate::TimeStamp;
        use crate::LinkType;
        let b = Brain::build("2026/2/2", "Alex");
        let mut tn = ThoughtNode::new("question", 9);
        let tn2 = ThoughtNode::new("question", 10);
        tn.links.push(Link {
            src: Arc::new(tn.clone()),
            des: Arc::new(tn2.clone()),
            time_stamp: TimeStamp {time: 0},
            // weight: f32,
            ltype: LinkType::Causal{reason: "".to_string()}
        });
        b.save(tn.clone());
        b.save(tn2.clone());
        let links = b.get_neighber(tn.id, 1);
        assert_eq!(links.len(), 1);
        assert_eq!(links[0].src.id, 9);
    }
}
