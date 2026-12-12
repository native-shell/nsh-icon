//! The [Wonder Icons](https://wonder.design/icons) for [Native Shell](https://nsh.dev) apps, drawn by
//! [`nsh_icon`] in the text color around them: [`Wonder`].
//!
//! ```ignore
//! use nsh_icon_wonder::{Wonder, icon};
//!
//! view().child(icon(Wonder::Search))
//! ```
//!
//! In TSX (`nsh add nsh-icon-wonder`):
//!
//! ```tsx
//! import { Icon } from "nsh-icon";
//! import { Search } from "nsh-icon-wonder";
//!
//! <Icon icon={Search} class="text-muted-foreground" />
//! ```
//!
//! Every icon is a constant: an app's binary holds the ones its code names,
//! and its bundle the ones its TSX imports.

mod icons;

use nsh_core::prelude::*;

pub use icons::Wonder;
/// What draws the icons, from [`nsh_icon`].
pub use nsh_icon::{Icon, icon, icon_set, labeled_icon};

/// The icons reach TSX as TSX (`nsh-icon-wonder`, `tsx/index.ts`), drawn by
/// `nsh-icon`'s `<Icon>`; this module exports nothing, and makes the crate
/// an nshm.
#[native_module("nsh-icon-wonder/native")]
fn native(_registry: &mut Registry) {}
