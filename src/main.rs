use pest::{Parser};

#[derive(pest_derive::Parser)]
#[grammar = "./grammar.pest"]
pub struct Grammar;

fn main() -> anyhow::Result<()>{
    let a = Grammar::parse(Rule::file,"999,-111.111,-0.5\n")?;
    println!("{:?}",a);

    Ok(())
}
