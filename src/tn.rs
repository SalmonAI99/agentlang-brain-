use std::sync::Arc;
use std::sync::mpsc;
use crate::Generator;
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

#[derive(Debug, Clone)]
pub enum LinkType {
    Causal {reason: String},
    Semantic {score: f32} //similarity score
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
    pub ltype: LinkType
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


#[derive(Debug, Clone)]
enum ThoughtNodeStatus{
    Complete{result: Option<ThoughtResult>},
    Ongoing,
    Error{err_msg: String},
}
// base node in the "brain"
#[derive(Debug, Clone)]
pub struct ThoughtNode{
    context: Context, //the context for this thought node, basically the input for generation
    // invocation: Invocation, //out dated
    status: ThoughtNodeStatus, // The status of this thought node
    pub id: u32, // the unique id for each thoughtnode
    modification_timestamp: TimeStamp,
    pub links: Vec<Link>,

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
impl std::fmt::Display for Context{
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result{
        let concat = self.paragraphs.iter().fold(String::new(), |acc, x| acc + &x.content);
        write!(f, "{}", concat)
    }
}

impl ThoughtNode {
    pub fn new(question: &str, id: u32) -> Self {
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
