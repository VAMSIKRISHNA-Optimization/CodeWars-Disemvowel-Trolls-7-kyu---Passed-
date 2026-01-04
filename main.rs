fn disemvowel(s: &str) -> String 
{
    let ans: String = s.chars().filter(|c| !"aeiouAEIOU".contains(*c)).collect();
    ans
}

fn main ()
{
    println!("{:?}", disemvowel("This website is for losers LOL!"));
}
