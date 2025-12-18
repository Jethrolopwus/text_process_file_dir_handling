// ===================================
// Rust Regular Expressions - Basic Example
// ===================================

extern crate regex;
use regex::Regex;

fn main() {
//   let re = Regex::new(r"[prt]ain").unwrap();
//   let text = "The rain in Spain stays mainly in the plain.";

//   println!("The Text has a match: {:?}", re.is_match(text));
//   println!("The text has a match: {:?}", re.find(text));

//   for cap in re.captures_iter(text) {
//     println!("Found match: {}", &cap[0]);
//   }

    // let re = Regex::new(r"gr[ae]y").unwrap();
//     let text = "The gray, graye and grey colors are both represented.";

//       for cap in re.captures_iter(text) {
//     println!("Found match: {}", &cap[0]);
//   }

    // let re = Regex::new(r"[^a-z]ain").unwrap();
    // let text = "main, rain, pain, gain, bain, Zain";

    //   for cap in re.captures_iter(text) {
    // println!("Found match: {}", &cap[0]);

    //   }

    // let re = Regex::new(r"\d\d\d\d\d\d").unwrap();
    // let re = Regex::new(r"\d......").unwrap();

    // let text = "my phone number is 12789080790 and the second number is 203456";

    //   for cap in re.captures_iter(text) {
    // println!("Found match: {}", &cap[0]);
      
    //   }

      // to macth at the start of the string use ^
    //   let re = Regex::new(r"^aba").unwrap();
    //   let text = "aba  baba abc bc ab";

    //   for cap in re.captures_iter(text) {
    // println!("Found match: {}", &cap[0]);
      
    //   }


    //     let re = Regex::new(r"^bc$").unwrap();
    //   let text = "aba  abc bc";

    //   for cap in re.captures_iter(text) {
    // println!("Found match: {}", &cap[0]);
      
    //   }

    // let re = Regex::new(r"^\d\d$").unwrap();
    // let text = "12 ";

    // let re = Regex::new(r"\b\w*").unwrap();
    // let text = "Hi my name is Jethro";

    //   for cap in re.captures_iter(text) {
    // println!("Found match: {}", &cap[0]);
    //   }

      // ===================================
      // Regex  Repeatitions and qualifiers
        // ===================================

        // let ge = Regex::new(r"a?aa").unwrap();
        // let text = "aa aaa abba acss";
        // for cap in ge.captures_iter(text) {
        //     println!("Found match: {}", &cap[0]);
        // }


        // let ge = Regex::new(r"\w?\w?\w?.rs").unwrap();
        // let text = "file.rs file.rs file12.rs file123.rs ";

      
      
        //   for cap in ge.captures_iter(text) {
        //     println!("Found match: {}", &cap[0]);
        // }

        // let ge = Regex::new(r"a+").unwrap();
        // let text = "a aa aaaa abba acss";

        //    for cap in ge.captures_iter(text) {
        //     println!("Found match: {}", &cap[0]);
        // }


        let re = Regex::new(r"\w{2,4}").unwrap();
        let text = "Hi You are excited because of the gift yeah?";
        for cap in re.captures_iter(text) {
            println!("Found match: {}", &cap[0]);
        }   

        let ye = Regex::new(r"(\d{4})- (\d{2})- (\d{2})").unwrap();

        let text = "2023- 05- 30, 2024- 06- 01 and 2022- 12- 31";

        for cap in ye.captures_iter(text) {
            println!("month: {}, day: {}, year: {}, the whole: {} ", &cap[2], &cap[3], &cap[1], &cap[0]);
        }


        // ===================================
        // string literals
        // ===================================


        let str = r#"the main said "Hello World""#;
        println!("{}", str);

        let jason_str = r#"
        {
            "name": "Jethro",
            "age": 26,
            "city": "New York"
        }        "#;
        println!("{}", jason_str);


}


