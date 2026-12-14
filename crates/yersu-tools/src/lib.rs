//! Tool implementations offered to the agent: climate, sun hours, product search, link check.
//!
//! Does not do: run the agent loop; never depends on yersu-core.

pub mod climate;
pub mod link_check;
pub mod product_search;
pub mod sun_hours;

use yersu_types::Tool;

/// All built-in tools.
pub fn all() -> Vec<Box<dyn Tool>> {
    vec![
        Box::new(climate::Climate),
        Box::new(sun_hours::SunHours),
        Box::new(product_search::ProductSearch),
        Box::new(link_check::LinkCheck),
    ]
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    #[test]
    fn all_tools_have_unique_names() {
        let tools = super::all();
        assert_eq!(tools.len(), 4);
        let mut names: Vec<String> = tools.iter().map(|t| t.spec().name).collect();
        names.sort();
        names.dedup();
        assert_eq!(names.len(), 4);
    }
}
