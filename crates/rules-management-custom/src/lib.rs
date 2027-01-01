//! What the server offers: the assembled rules as a resource, and the tools to find and change them.

mod assembled;
mod place;

pub use assembled::Assembled;
pub use place::serve;

mcpref_tools::tools! {
    // One line for each file, such as `get_forecast,`.
    configure_project,
    find_entries,
    save_entry,
}
