mod codeblock;
mod context;
mod markdown;
mod shortcode;

use shortcode::{extract_shortcodes, insert_md_shortcodes};

use crate::{markdown::markdown_to_html};
pub use crate::markdown::Rendered;
pub use context::RenderContext;

pub fn render_content(content: &str, context: &RenderContext) -> Vec<markdown::Rendered> {
    let mut result: Vec<markdown::Rendered> = Vec::new();
    if content.contains("::chunk::") {
        let mut chunks = content.split("::chunk::");
        result.push(markdown_to_html(&chunks.next().unwrap(), context, Vec::new()).unwrap()); // push first chunk without further processing.
        for chunk in chunks {
            let mut chunk_parts = chunk.split("::");
            let chunk_id: Option<&str> = chunk_parts.next();
            let chunk_content = chunk_parts.next();

            //let definitions = context.shortcode_definitions.as_ref();
            // Extract all the defined shortcodes
            // match extract_shortcodes(chunk, definitions) {
            //     Ok((chunk, html_shortcodes)) => {
            //         chunk = chunk;
            //         html_shortcodes = html_shortcodes;
            //     },
            //     Err(error) => println!("Error: {}", error),
            // }


            // // Step 1: we render the MD shortcodes before rendering the markdown so they can get processed
            // match insert_md_shortcodes(chunk, shortcodes, &context.tera_context, &context.tera) {
            //     Ok((chunk, html_shortcodes)) => {
            //         chunk = chunk;
            //         html_shortcodes = html_shortcodes;
            //     },
            //     Err(error) => println!("Error: {}", error),
            // }
                
            // Step 2: we render the markdown and the HTML markdown at the same time
            
            result.push(markdown_to_html(&chunk_content.unwrap(), context, Vec::new()).unwrap());

            // TODO: Here issue #1418 could be implemented
            // if do_warn_about_unprocessed_md {
            //     warn_about_unprocessed_md(unprocessed_md);
            // }
        }
    } else {
        result.push(markdown_to_html(&content, context, Vec::new()).unwrap());
    }
    return result;
}
