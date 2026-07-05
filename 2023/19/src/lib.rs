use common::Answer;
use nom::{
    IResult, Parser,
    branch::alt,
    bytes::complete::tag,
    character::{
        complete::{alpha1, digit1, newline},
        one_of,
    },
    multi::separated_list1,
    sequence::delimited,
};
use rustc_hash::FxHashMap;

type IntType = u16;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
struct WorkflowName<'a>(&'a str);

struct Part {
    x: IntType,
    m: IntType,
    a: IntType,
    s: IntType,
}

impl Part {
    fn get(&self, prop: &Property) -> IntType {
        match prop {
            Property::X => self.x,
            Property::M => self.m,
            Property::A => self.a,
            Property::S => self.s,
        }
    }

    fn sum(&self) -> usize {
        self.x as usize + self.m as usize + self.a as usize + self.s as usize
    }
}

#[derive(Debug, Clone)]
enum Property {
    X,
    M,
    A,
    S,
}

impl From<char> for Property {
    fn from(value: char) -> Self {
        match value {
            'x' => Property::X,
            'm' => Property::M,
            'a' => Property::A,
            's' => Property::S,
            _ => unreachable!(),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Outcome<'a> {
    Forwarded(WorkflowName<'a>),
    Accepted,
    Rejected,
}

#[derive(Debug, Clone)]
enum Rule<'a> {
    Less(Property, IntType, Outcome<'a>),
    Greater(Property, IntType, Outcome<'a>),
    Default(Outcome<'a>),
}

#[derive(Debug, Clone)]
struct Workflow<'a> {
    name: WorkflowName<'a>,
    rules: Vec<Rule<'a>>,
}

type WorkflowDict<'a> = FxHashMap<WorkflowName<'a>, Workflow<'a>>;

fn workflow_name(s: &str) -> IResult<&str, WorkflowName<'_>> {
    let (s, name) = alpha1(s)?;

    Ok((s, WorkflowName(name)))
}

fn parse_int(s: &str) -> IResult<&str, IntType> {
    use nom::combinator::map;

    map(digit1, |i: &str| {
        i.parse::<IntType>().expect("Invalid number")
    })
    .parse(s)
}

fn parse_outcome(s: &str) -> IResult<&str, Outcome<'_>> {
    let (s, name) = alpha1(s)?;
    let outcome = match name {
        "A" => Outcome::Accepted,
        "R" => Outcome::Rejected,
        s => Outcome::Forwarded(WorkflowName(s)),
    };

    Ok((s, outcome))
}

// a<2006:qkq
// parses the following pattern: property comparison value outcome
fn workflow_rule(s: &str) -> IResult<&str, Rule<'_>> {
    let (s, property) = one_of("xmas").parse(s)?;
    let property = Property::from(property);
    let (s, comp) = one_of("<>").parse(s)?;
    let (s, num) = parse_int(s)?;
    let (s, _) = tag(":").parse(s)?;
    let (s, outcome) = parse_outcome(s)?;

    let rule = match comp {
        '<' => Rule::Less(property, num, outcome),
        '>' => Rule::Greater(property, num, outcome),
        _ => unreachable!(),
    };

    Ok((s, rule))
}

fn default_rule(s: &str) -> IResult<&str, Rule<'_>> {
    let (s, outcome) = parse_outcome(s)?;

    Ok((s, Rule::Default(outcome)))
}

fn rules(s: &str) -> IResult<&str, Vec<Rule<'_>>> {
    separated_list1(tag(","), alt((workflow_rule, default_rule))).parse(s)
}

fn workflow(s: &str) -> IResult<&str, Workflow<'_>> {
    let (s, name) = workflow_name(s)?;
    let (s, rules) = delimited(tag("{"), rules, tag("}")).parse(s)?;

    Ok((s, Workflow { name, rules }))
}

fn rating(s: &str) -> IResult<&str, Part> {
    let (s, _) = tag("{x=").parse(s)?;
    let (s, x) = parse_int(s)?;
    let (s, _) = tag(",m=").parse(s)?;
    let (s, m) = parse_int(s)?;
    let (s, _) = tag(",a=").parse(s)?;
    let (s, a) = parse_int(s)?;
    let (s, _) = tag(",s=").parse(s)?;
    let (s, s_) = parse_int(s)?;
    let (s, _) = tag("}").parse(s)?;

    Ok((s, Part { x, m, a, s: s_ }))
}

fn parse(s: &str) -> (WorkflowDict<'_>, Vec<Part>) {
    let mut parts = s.split("\n\n");
    let (_, workflows) = separated_list1(newline, workflow)
        .parse(parts.next().unwrap())
        .unwrap();
    let (_, ratings) = separated_list1(newline, rating)
        .parse(parts.next().unwrap())
        .unwrap();

    let workflows = workflows
        .into_iter()
        .map(|wf| (wf.name, wf))
        .collect::<WorkflowDict>();

    (workflows, ratings)
}

fn run_workflow<'a>(
    part: &Part,
    workflows: &WorkflowDict<'a>,
    name: &WorkflowName<'a>,
) -> Outcome<'a> {
    let wf = workflows.get(name).unwrap();

    for rule in &wf.rules {
        let outcome = match rule {
            Rule::Less(p, v, o) if part.get(p) < *v => o,
            Rule::Greater(p, v, o) if part.get(p) > *v => o,
            Rule::Default(o) => o,
            _ => continue,
        };

        if let Outcome::Forwarded(w) = outcome {
            return run_workflow(part, workflows, w);
        } else {
            return *outcome;
        }
    }

    unreachable!()
}

pub fn step1(s: &str) -> Answer {
    let (workflows, parts) = parse(s);

    parts
        .iter()
        .filter(|part| run_workflow(part, &workflows, &WorkflowName("in")) == Outcome::Accepted)
        .map(|part| part.sum())
        .sum::<usize>()
        .into()
}

#[derive(Debug, Clone, Copy)]
struct Range(IntType, IntType);

impl Default for Range {
    fn default() -> Self {
        Self(1, 4000)
    }
}

impl Range {
    fn size(&self) -> usize {
        self.1 as usize - self.0 as usize + 1
    }
}

#[derive(Debug, Clone, Copy, Default)]
struct PropRange {
    x: Range,
    m: Range,
    a: Range,
    s: Range,
}

impl PropRange {
    fn split(&self, prop: &Property, value: IntType) -> [Self; 2] {
        let mut copies = [*self, *self];

        match prop {
            Property::X => {
                copies[0].x.1 = value;
                copies[1].x.0 = value + 1;
            }
            Property::M => {
                copies[0].m.1 = value;
                copies[1].m.0 = value + 1;
            }
            Property::A => {
                copies[0].a.1 = value;
                copies[1].a.0 = value + 1;
            }
            Property::S => {
                copies[0].s.1 = value;
                copies[1].s.0 = value + 1;
            }
        };

        copies
    }

    fn combinations(&self) -> usize {
        self.x.size() * self.m.size() * self.a.size() * self.s.size()
    }

    fn apply_split(&self, prop: &Property, less: bool, v: IntType) -> (Self, Self) {
        if less {
            let parts = self.split(prop, v - 1);
            (parts[0], parts[1])
        } else {
            let parts = self.split(prop, v);
            (parts[1], parts[0])
        }
    }
}

fn dispatch(
    matched: PropRange,
    rest: PropRange,
    outcome: &Outcome,
    workflows: &WorkflowDict<'_>,
    acc: &mut Vec<PropRange>,
) -> PropRange {
    match outcome {
        Outcome::Accepted => acc.push(matched),
        Outcome::Forwarded(n) => process_workflow(matched, workflows, n, acc),
        Outcome::Rejected => {}
    };

    rest
}

fn process_workflow(
    mut pr: PropRange,
    workflows: &WorkflowDict<'_>,
    wf: &WorkflowName<'_>,
    acc: &mut Vec<PropRange>,
) {
    let wf = workflows.get(wf).unwrap();
    for rule in &wf.rules {
        match rule {
            Rule::Less(p, v, o) => {
                let (matched, rest) = pr.apply_split(p, true, *v);
                pr = dispatch(matched, rest, o, workflows, acc);
            }
            Rule::Greater(p, v, o) => {
                let (matched, rest) = pr.apply_split(p, false, *v);
                pr = dispatch(matched, rest, o, workflows, acc);
            }
            // No need to return as the default rule is always the last
            Rule::Default(Outcome::Forwarded(n)) => process_workflow(pr, workflows, n, acc),
            Rule::Default(Outcome::Accepted) => acc.push(pr),
            Rule::Default(Outcome::Rejected) => {}
        }
    }
}

pub fn step2(s: &str) -> Answer {
    let (workflows, _) = parse(s);
    let mut accepted_ranges = vec![];
    let proprange = PropRange::default();

    process_workflow(
        proprange,
        &workflows,
        &WorkflowName("in"),
        &mut accepted_ranges,
    );

    accepted_ranges
        .iter()
        .map(|r| r.combinations())
        .sum::<usize>()
        .into()
}

#[cfg(test)]
mod test {
    use super::*;
    use parameterized::parameterized;

    const INPUT: &str = r#"px{a<2006:qkq,m>2090:A,rfg}
pv{a>1716:R,A}
lnx{m>1548:A,A}
rfg{s<537:gd,x>2440:R,A}
qs{s>3448:A,lnx}
qkq{x<1416:A,crn}
crn{x>2662:A,R}
in{s<1351:px,qqz}
qqz{s>2770:qs,m<1801:hdj,R}
gd{a>3333:R,R}
hdj{m>838:A,pv}

{x=787,m=2655,a=1222,s=2876}
{x=1679,m=44,a=2067,s=496}
{x=2036,m=264,a=79,s=2244}
{x=2461,m=1339,a=466,s=291}
{x=2127,m=1623,a=2188,s=1013}"#;

    #[test]
    fn step1_computes_expected_sample_result() {
        assert_eq!(step1(INPUT), Answer::Unsigned(19_114));
    }

    #[test]
    fn workflow_parses_entire_line() {
        let s = "px{a<2006:qkq,m>2090:A,rfg}";

        let (_, wf) = workflow(s).unwrap();
        assert_eq!(wf.name.0, "px");
    }

    #[parameterized(input = {"foo", "b{"}, remainder = {"", "{"})]
    fn workflow_name_recognises_alphas(input: &str, remainder: &str) {
        let (s, _) = workflow_name(input).unwrap();
        assert_eq!(s, remainder);
    }

    #[parameterized(input = {"A", "R", "foo"}, output = {Outcome::Accepted, Outcome::Rejected, Outcome::Forwarded(WorkflowName("foo"))})]
    fn parse_outcome_handles_all_three_cases(input: &str, output: Outcome) {
        let (_, result) = parse_outcome(input).unwrap();
        assert_eq!(result, output);
    }

    #[test]
    fn step2_computes_expected_sample_result() {
        assert_eq!(step2(INPUT), Answer::Unsigned(167_409_079_868_000));
    }
}
