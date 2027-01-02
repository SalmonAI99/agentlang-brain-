use std::{ops::Deref, sync::{Arc, Weak, atomic, mpsc}};
use crate::{Generator, GeneratorError};
use std::collections::HashMap;

#[derive(Debug, Clone)]
struct ThoughtResult {
    answer: String
}

#[derive(Debug)]
struct ThoughtError {
    err_msg: String
}
enum Identifier {
    Entities(Vec<String>),
    Tags(Vec<String>)
}

pub trait AgentDisplay {
    fn display(&self) -> String;
}

#[derive(Debug, Clone)]
pub enum LinkType {
    Causal {reason: String},
    Semantic {score: f32}, //similarity score
    // Process {tp: Arc<ThoughtProcess>} // appeared in a same process
}

#[derive(Debug, Clone)]
pub struct TimeStamp {
    pub time: u32
}
#[derive(Debug, Clone)]
pub struct Link {
    pub src: Arc<ThoughtNode>,
    pub des: Arc<ThoughtNode>,
    pub time_stamp: TimeStamp,
    // weight: f32,
    pub ltype: LinkType,
    pub weight: u32
}
#[derive(Debug, Clone)]
struct Evidence {
    anchor_text: String,
    ptr: Weak<Paragraph>
}
#[derive(Debug, Clone)]
pub enum Message {
    Sys(String),
    Prompt(String),
    Question(String),
    Env(String),
    AI(String)
}
//todo: add support for indexing files
//built for evidence chaining
#[derive(Debug, Clone)]
pub struct Paragraph {
    pid: String, //paragraph id
    messeages: Vec<Message>, 
    content: String, // out dated thing but here only to prototype
    evidence: Vec<Evidence>, 
    vector: Option<Vec<f32>>
}
#[derive(Debug, Clone)]
pub struct Context {
    pub paragraphs: Vec<Arc<Paragraph>>, //paragraph is something registered somewhere
    pub inverse_token_map: HashMap<String, u32>,
    pub embedding: Vec<f32>
}
impl Context {
    fn new() -> Self{
        Self {
            paragraphs: vec!(),
            inverse_token_map: HashMap::new(),
            embedding: vec!()
        }
    }
}
pub trait Summary {
    fn summarize(&self, topic: Option<String>) -> String;
}
enum VerbosityLevel {
    Light,
    Medium,
    High
}

// thoughtnode impl Neuron
pub trait Neuron {
    fn link(&mut self, link: Link); //links the neuron to the other

    //"manifest self to other neurons"
    fn manifest(&self, verbosity: VerbosityLevel) -> String;
    //"invoke this node"
    fn invoke(&mut self) -> Result<Message, GeneratorError>;
    //"split one task to multi"
    fn split(&mut self, msg: Message) -> Vec<Arc<ThoughtNode>> ;
    //"propagate the task to some other nodes"
    fn set_trigger();
}

impl Neuron for ThoughtNode {
    fn link(&mut self, link: Link) {
        self.links.push(link.clone());
    }
    fn manifest(&self, verbosity: VerbosityLevel) -> String {
        match verbosity {
            VerbosityLevel::Light => {
                format!("ThoughtNode: state {:?}", self.status)
            },
            VerbosityLevel::Medium => {
                format!("medium")
            },
            VerbosityLevel::High => {
                format!("high")
            }
        }
    }
    fn invoke(&mut self) -> Result<Message, GeneratorError> {
        self.invoke()
    }
    fn split(&mut self, msg: Message) -> Vec<Arc<ThoughtNode>> {
        //todo: 
        //1, create a new node and register
        //2, change all the links so that it points to both
        todo!("Read how does nano codex implement subagent")
    }
    fn set_trigger() {
        todo!("")
    }
}

impl Summary for Context {
    fn summarize(&self, topic: Option<String>) -> String {
        "[summary]".to_owned()
    }
}

#[derive(Debug, Clone)]
enum ThoughtNodeStatus{
    Complete{result: Option<ThoughtResult>},
    Ongoing{task: String},
    Error{err_msg: String},
}
//the unit task sent to each thought node
#[derive(Debug, Clone)]
pub enum Task {
    UserQuery(String),
    UserAssign(String),
    TNAssign(String),
    TNQuery(String)
}
// base node in the "brain"
#[derive(Debug, Clone)]
pub struct ThoughtNode{
    context: Context, //the context for this thought node, basically the input for generation
    status: ThoughtNodeStatus, // The status of this thought node
    pub id: u32, // the unique id for each thoughtnode
    pub modification_timestamp: TimeStamp,
    pub links: Vec<Link>,
    generator: Generator,
    tasks: Vec<Task> //the tasks that this thoughtnode took

    // identifier: Identifier,
    // env: Environment
}

impl ThoughtNode {
    pub fn new(question: &str, id: u32) -> Self {
        Self {
            context: Context {
                paragraphs: vec!(),
                inverse_token_map: HashMap::new(),
                embedding: vec!()
            },
            status: ThoughtNodeStatus::Ongoing{task: "".to_owned()},
            id: id,
            modification_timestamp: TimeStamp{time: 0},
            links: vec!(),
            tasks: vec!(),
            generator: Generator::new()
        }
    }
    // these should be interface for Neurons
    //todo: add a layer between retrievals
    fn retrieve(tn: &ThoughtNode, query: &str) -> String {tn.context.summarize(Some(query.to_owned()))}
    //skills
    fn compile_skill(){todo!("aot compilation for skills")}
    fn to_skill() {todo!("write down the thinking procedure as skill")}
    pub fn set_context(&mut self, ctx: &Context) {
        self.context = ctx.clone();
    }
    pub fn set_generator(&mut self, generator: Generator) {
        self.generator = generator;
    }
    pub fn invoke(&mut self) -> Result<Message, GeneratorError> {
        let paragraphs = &self.context.paragraphs;
        let messages_str_vec: Vec<String> = paragraphs.iter().map(|arc_p: &Arc<Paragraph>|{
            let msgs = &arc_p.messeages;
            let msgs_str_vec: Vec<String> = msgs.iter().map(|msg|{format!("{:?}", msg)}).collect();
            msgs_str_vec.iter().fold("".to_string(), |mut msg_concat, msg_str|{msg_concat.push_str(msg_str); msg_concat})
        }).collect();
        let messages_str = messages_str_vec.iter().fold("".to_string(), |mut conc, str|{conc.push_str(str); conc});
        let gend = self.generator.generate(&messages_str)?;
        Ok(Message::AI(gend))
    } 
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

impl Paragraph {
    fn new() -> Self{
        Self {
            pid: "".to_string(),
            messeages: vec!(),
            content: "".to_string(),
            evidence: vec!(),
            vector: None
        }
    }
}
impl From<&Vec<Message>> for Paragraph {
    fn from(vmsg: &Vec<Message>) -> Paragraph{
        let newp = Paragraph::new();
        Paragraph {
            messeages: vmsg.clone(),
            ..newp
        }
    }
}



// todo: seems AsRef is not a good thing to add in this
// scenerio
// impl AsRef<str> for Paragraph {
//     fn as_ref(&self) -> &str {
//         &self.messeages.iter().fold("".to_owned(), |combined: String, msg: &Message|
//             { 
//                 combined + &format!("{:?}", msg)
//             })
//     }
// }
//
// impl AsRef<str> for Context {
//     fn as_ref(&self) -> &str {
//         &self.paragraphs.iter().fold("".to_owned(), |combined: String, p: &Arc<Paragraph>|
//             { 
//                 let p: Paragraph = (*p).deref().clone();
//                 combined + p.as_ref()
//             })
//     }
// }






// deprecated invoke with tot expansion
//todo: should use async
    //todo: each thought nodes should have its own way of generation
    //todo: this function is ToT, change correspondingly
    // fn invoke(  
    //             //&mut self,
    //             thought_process: Option<&ThoughtProcess>, 
    //             context: String, 
    //             new_nodes_ids: &mut Vec<u32>, 
    //             step: u32,
    //             generator: Generator
    //         ) -> Result<ThoughtResult, ThoughtError> {
    //     let thinking_result = generator.generate(&("think".to_owned() + &context));
    //     let reflect = generator.generate(&("reflect".to_owned() + thinking_result));
    //     if !(reflect == "proceed") && !(step == 0) {
    //         let mut questions: Vec<&str> = vec!("q1", "q2", "q3");
    //         let mut result: Vec<ThoughtResult> = vec!();
    //         for i in 0..(new_nodes_ids.len() as u32 / step - 1) { 
    //             if questions.is_empty() { continue; }
    //             let id = new_nodes_ids.pop().unwrap();
    //             let question = questions.pop().unwrap();
    //             // instantiate new nodes
    //             // self.to.push(Arc::new(ThoughtNode::new(question, id)));
    //             self.links.push(Link{ 
    //                                 src: Arc::new(self.clone()), 
    //                                 des: Arc::new(ThoughtNode::new(question, id)),
    //                                 time_stamp: TimeStamp{time: 2},
    //                                 ltype: LinkType::Causal {reason: "generation for question".to_owned()}
    //                                 });
    //             let len = self.links.len();
    //             result.push(Arc::get_mut(&mut self.links[len-1].des).unwrap().invoke(thought_process, context.clone() + reflect.clone(), new_nodes_ids, step.clone()-1, generator.clone()).unwrap());
    //             if let Some(thought_proc) = thought_process {
    //                 // thought_proc.thought_tree.add_child(self.id, ntn)
    //             }
    //         }
    //         //collect the results from child tn and generate the final answer
    //         self.status = ThoughtNodeStatus::Complete{result: Some(ThoughtResult{answer: reflect.to_string()})};
    //         Ok(ThoughtResult{answer: generator.generate(&result.iter()
    //                                                           .fold(ThoughtResult{answer: "".to_string()}, |combined: ThoughtResult, result: &ThoughtResult|
    //                                                             { 
    //                                                                 ThoughtResult {answer: combined.answer + &result.answer }
    //                                                             }).answer
    //                                                     ).to_string()})
    //     } else {
    //         // the reflection decide to stop at this point
    //         self.status = ThoughtNodeStatus::Complete{result: Some(ThoughtResult{answer: reflect.to_string()})};
    //         Ok(ThoughtResult{answer: reflect.to_string()})
    //     }
    // }
    //
