use clap::Parser;
use std::path::PathBuf;
use std::fs;
use pulldown_cmark::{Parser as MdParser, Options, html};

#[derive(Parser,Debug)]
struct Args{
    #[arg(long,short)]

    input:PathBuf,
    #[arg(long,short)]

    output:PathBuf,
    #[arg(long,short,default_value_t=false)]

    preview:bool
}
fn main(){
    let args=Args::parse();
    println!("{:?}",args);

let markdown=match fs::read_to_string(&args.input){
    Ok(data)=>data,
    Err(err)=>{println!("file not found {}",err) ;return;},
};



let mut options=Options::empty();
options.insert(Options::ENABLE_STRIKETHROUGH);
let parser=MdParser::new_ext(&markdown,options);
let mut html_output=String::new();
html::push_html(&mut html_output,parser);
// println!("this is html output{:?}",html_output);
let full_html = format!(r#"<!DOCTYPE html>
<html lang="en">
<head>
    <meta charset="UTF-8" />
    <meta name="viewport" content="width=device-width, initial-scale=1" />
    <title>Markdown Preview</title>
    <style>
        body {{
            font-family: 'Segoe UI', Tahoma, Geneva, Verdana, sans-serif;
            max-width: 800px;
            margin: 3rem auto;
            padding: 2rem;
            line-height: 1.7;
            background-color: #fdfdfd;
            color: #333;
        }}
        h1, h2, h3 {{
            color: #2c3e50;
        }}
        a {{
            color: #007acc;
            text-decoration: none;
        }}
        a:hover {{
            text-decoration: underline;
        }}
        pre {{
            background-color: #f6f8fa;
            padding: 1em;
            overflow-x: auto;
            border: 1px solid #ddd;
            border-radius: 5px;
        }}
        code {{
            font-family: monospace;
            background-color: #f6f8fa;
            padding: 2px 4px;
            border-radius: 4px;
        }}
        blockquote {{
            border-left: 4px solid #dfe2e5;
            margin: 1.5em 0;
            padding: 0.5em 1em;
            color: #6a737d;
            background: #f9f9f9;
        }}
        table {{
            width: 100%;
            border-collapse: collapse;
            margin: 1em 0;
        }}
        th, td {{
            border: 1px solid #ccc;
            padding: 8px 12px;
            text-align: left;
        }}
        th {{
            background-color: #f2f2f2;
        }}
        ul, ol {{
            margin: 1em 0;
            padding-left: 2em;
        }}
    </style>
</head>
<body>
{}</body>
</html>
"#, html_output);


let write_result=fs::write(&args.output,full_html);
match write_result{
    Ok(_)=>println!("file written successfully"),
    Err(err)=>println!("error writing file: {}",err)
}
if args.preview{
   let preview=open::that(&args.output);
match preview{
    Ok(_)=>println!("preview opened successfully"),
    Err(err)=>println!("error opening preview: {}",err)
    
}
}


}