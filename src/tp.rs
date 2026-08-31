// To note a trace
#[derive(Clone, Debug)]
enum ThoughtProcessNode {
    OneToMany(Arc<ThoughtNode>, Vec<Arc<ThoughtNode>>),
    ManyToOne(Vec<Arc<ThoughtNode>>, Arc<ThoughtNode>)
}
// the "thought tree"
#[derive(Clone, Debug)]
struct ThoughtProcess {
    base_question: String,
    // thought_tree: Tree<Rc<ThoughtNode>>,
    steps: Vec<ThoughtProcessNode>, //the node in a thought process
    root: u32,
    save_nodes: bool,
    solved: Arc<atomic::AtomicBool>
}

impl ThoughtProcess {
    fn new(q: &str) -> Self {
        Self {
            base_question: q.to_owned(),
            steps: vec!(),
            root: 0,
            save_nodes: true,
            solved: Arc::new(atomic::AtomicBool::new(false))
        }
    }
}