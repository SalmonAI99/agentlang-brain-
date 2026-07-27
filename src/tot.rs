

fn main() {
    
    let span = |x: String| {vec!(0; 3).iter().map(|i|{ x.clone()}).collect()};
    let mut cnt = 0u32; 
    let ans = tot_bfs("hh".to_string(), 4, |x| {cnt += 1; cnt}, span).unwrap();
    println!("{}", ans);
    let formatted = standard_prompt("inptut");
    println!("{}", formatted);
    // println!(standard_prompt, input="input".to_string());
    // let mut x = 0;
    // for i in 0..3{
    //     x += 1;
    //     println!("{}", x);
    // }
}

fn tot_bfs(question: String,        
            step: usize, 
            mut value: impl FnMut(String) -> u32, 
            span: impl Fn(String) -> Vec<String>) -> Result<String, String> {
    let mut q = vec!(question);
    for i in 0..step {
        let q_spanned: Vec<String> = q.iter()
                                .map(|_q|{span(_q.to_string())}).collect::<Vec<_>>()
                                .into_iter().inspect(|x|{}).flatten().collect();
        let mut vs: Vec<_> = q_spanned.iter().map(|_q|{(value(_q.to_string()), _q)}).collect();
        let _ = &vs[..].sort_by(|a, b| {a.0.cmp(&b.0)});
        q = vs.iter().map(|vs| {(vs.1).clone()}).collect();
        // println!("step: {}, q: {:?}, vs: {:?}", i, q, vs);
    }
    Ok(format!("the answer is: {:?}", q))
}

fn value_prompt(input: &str) -> String {
    format!("Evaluate if given numbers can reach 24 (sure/likely/impossible)
    10 14
    10 + 14 = 24
    sure
    11 12
    11 + 12 = 23
    12 - 11 = 1
    11 * 12 = 132
    11 / 12 = 0.91
    impossible
    4 4 10
    4 + 4 + 10 = 8 + 10 = 18
    4 * 10 - 4 = 40 - 4 = 36
    (10 - 4) * 4 = 6 * 4 = 24
    sure
    4 9 11
    9 + 11 + 4 = 20 + 4 = 24
    sure
    5 7 8
    5 + 7 + 8 = 12 + 8 = 20
    (8 - 5) * 7 = 3 * 7 = 21
    I cannot obtain 24 now, but numbers are within a reasonable range
    likely
    5 6 6
    5 + 6 + 6 = 17
    (6 - 5) * 6 = 1 * 6 = 6
    I cannot obtain 24 now, but numbers are within a reasonable range
    likely
    10 10 11
    10 + 10 + 11 = 31
    (11 - 10) * 10 = 10
    10 10 10 are all too big
    impossible
    1 3 3
    1 * 3 * 3 = 9
    (1 + 3) * 3 = 12
    1 3 3 are all too small
    impossible
    {input}", input=input)
}

fn standard_prompt(input: &str) -> String {format!("Use numbers and basic arithmetic operations (+ - * /) to obtain 24.
    Input: 4 4 6 8
    Answer: (4 + 8) * (6 - 4) = 24
    Input: 2 9 10 12
    Answer: 2 * 12 * (10 - 9) = 24
    Input: 4 9 10 13
    Answer: (13 - 9) * (10 - 4) = 24
    Input: 1 4 8 8
    Answer: (8 / 4 + 1) * 8 = 24
    Input: 5 5 5 9
    Answer: 5 + 5 + 5 + 9 = 24
    Input: {input}", input=input)
}

