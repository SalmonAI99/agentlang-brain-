// use std::io

use std::array;
mod tree;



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
#[derive(Debug, Clone)]
enum Invocation{
    Question {model: String, Context: Vec<u32>, question: String},
    Thinking {model: String, env: Environment, Context: Vec<u32>, thought: String},
    Reflection {model: String, Context: Vec<u32>, decision: String}
}

impl Invocation{
    fn invoke(){

    }
}
#[derive(Debug, Clone)]
enum ThoughtNodeStatus{
    Complete{result: Option<String>},
    Ongoing{current_invocation: Invocation},
    Error{err_msg: String},
}
// base node in the "brain"
#[derive(Debug, Clone)]
struct ThoughtNode{
    invocation: Invocation,
    status: ThoughtNodeStatus,
    id: u32,
}
// Thoughtnode display method
impl std::fmt::Display for ThoughtNode{
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result{
        let (invocation_type, context) = match &self.invocation{
            Invocation::Question { model: _, Context: _context, .. } => ("Question".to_string(), _context.clone()),
            Invocation::Thinking { model: _, Context: _context, .. } => ("Thinking".to_string(), _context.clone()),
            Invocation::Reflection { model: _, Context: _context, .. } => ("Reflection".to_string(), _context.clone())
        };
        let status = match self.status{
            ThoughtNodeStatus::Complete{..} => "COMPLETE".to_string(),
            ThoughtNodeStatus::Error{..} => "ERROR".to_string(),
            ThoughtNodeStatus::Ongoing{..} => "ONGOING".to_string(),
        };
        write!(f, "invocation: {}, context: {:?}, id: {}, status: {}", invocation_type, context, self.id, status)
    }
}

impl ThoughtNode {
    fn new(question: &str) -> Self{
        let invocation = Invocation::Question { model: "[model]".to_string(), Context: vec!(0), question: question.to_string() };
        Self{
            invocation: invocation.clone(),
            status: ThoughtNodeStatus::Ongoing{current_invocation: invocation},
            id: 0
        }
    }
}


// fn return_string() -> String{
//     "abc".to_string()
// }
// async fn async_fun() -> String{
//     return_string().await;
//     "abc".to_string()

// }

//ToT memory structure
impl Memory{
    fn new(content: &str, tn: &ThoughtNode) -> Self{
        Self{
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
    async fn append_str(&mut self, _str: &str) ->  Option<String>{
        self.content.push_str(_str);
        Some(self.content.clone())
    }
}


impl Generator{
    fn generate(&self, prompt: &str) -> &str{
        return "Generation result"
    }
}

impl Agent{
    fn new(_s: &str, role: &str) -> Self{
        Self {  name: _s.to_string(), 
                mem: Memory::new("abc", &ThoughtNode::new("what is the man")), 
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
    }
fn main() {
    // llm agent
    let ag = Agent::new("abc", "code debugger");
    let result = ag.generators[0].generate("question");
    // let async_fun_ret = async_fun();
    println!("result: {result}");
    ag.print();
}
