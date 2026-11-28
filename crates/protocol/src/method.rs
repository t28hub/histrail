//! The methods every client can call, tied to their params and results.

use schemars::{JsonSchema, Schema, SchemaGenerator};
use serde::Serialize;
use serde::de::DeserializeOwned;

use crate::jsonrpc::{Params, Request, Response};
use crate::pages;

/// The kind of client, taken from the transport a request arrived on so it cannot be faked.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ClientKind {
    /// The browser extension, through the Native Messaging proxy.
    Extension,
}

/// A type exportable to TypeScript when the `typescript` feature is on, and any type otherwise.
#[cfg(feature = "typescript")]
pub trait TypeScript: ts_rs::TS + 'static {}
#[cfg(feature = "typescript")]
impl<T: ts_rs::TS + 'static> TypeScript for T {}

/// A type exportable to TypeScript when the `typescript` feature is on, and any type otherwise.
#[cfg(not(feature = "typescript"))]
pub trait TypeScript {}
#[cfg(not(feature = "typescript"))]
impl<T> TypeScript for T {}

/// A request method, tying its name to its params and result.
pub trait Method {
    /// The `method` member, such as `pages/ingest`.
    const NAME: &'static str;
    /// The kinds of client allowed to call the method.
    const CLIENTS: &'static [ClientKind];
    /// The params without `_meta`, which [`crate::jsonrpc::Params`] adds.
    type Params: Serialize + DeserializeOwned + JsonSchema + TypeScript;
    /// The result of a successful call.
    type Result: Serialize + DeserializeOwned + JsonSchema + TypeScript;
}

/// What [`METHODS`] records about a [`Method`].
#[derive(Debug, Clone, Copy)]
pub struct MethodInfo {
    /// [`Method::NAME`].
    pub name: &'static str,
    /// [`Method::CLIENTS`].
    pub clients: &'static [ClientKind],
    /// Builds the schema of a whole request, with `_meta` in its params.
    pub request_schema: fn(&mut SchemaGenerator) -> Schema,
    /// Builds the schema of a whole response.
    pub response_schema: fn(&mut SchemaGenerator) -> Schema,
    /// Exports [`Method::Params`] and [`Method::Result`] to TypeScript, with the types they use, and returns them.
    #[cfg(feature = "typescript")]
    pub export_typescript: fn(&ts_rs::Config) -> Result<[ExportedType; 2], ts_rs::ExportError>,
}

/// A type exported to TypeScript, as another file refers to it.
#[cfg(feature = "typescript")]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExportedType {
    /// The type as TypeScript writes it, such as `IngestParams`.
    pub name: String,
    /// The file that declares it, relative to the output directory, or `None` for a built-in type such as `null`.
    pub path: Option<std::path::PathBuf>,
}

impl MethodInfo {
    /// Records the name, clients, schemas and TypeScript export of `M`.
    #[must_use]
    pub const fn of<M: Method>() -> Self {
        Self {
            name: M::NAME,
            clients: M::CLIENTS,
            request_schema: Request::<Params<M::Params>>::json_schema,
            response_schema: Response::<M::Result>::json_schema,
            #[cfg(feature = "typescript")]
            export_typescript: export_typescript::<M>,
        }
    }
}

/// Exports the params and result of `M` to TypeScript and returns them.
#[cfg(feature = "typescript")]
fn export_typescript<M: Method>(
    config: &ts_rs::Config,
) -> Result<[ExportedType; 2], ts_rs::ExportError> {
    use ts_rs::TS as _;
    M::Params::export_all(config)?;
    M::Result::export_all(config)?;
    Ok([exported::<M::Params>(config), exported::<M::Result>(config)])
}

/// Describes `T` as another TypeScript file refers to it.
#[cfg(feature = "typescript")]
fn exported<T: ts_rs::TS + 'static>(config: &ts_rs::Config) -> ExportedType {
    ExportedType {
        name: T::name(config),
        path: T::output_path(),
    }
}

/// Every method, so generated schemas and dispatch tables cannot miss one.
pub const METHODS: &[MethodInfo] = &[MethodInfo::of::<pages::Ingest>()];

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use super::*;

    #[test]
    fn names_each_method_once() {
        // Act
        let names: HashSet<_> = METHODS.iter().map(|method| method.name).collect();

        // Assert
        assert_eq!(names.len(), METHODS.len());
    }

    #[test]
    fn avoids_the_names_json_rpc_reserves() {
        // Act
        let reserved: Vec<_> = METHODS
            .iter()
            .map(|method| method.name)
            .filter(|name| name.starts_with("rpc."))
            .collect();

        // Assert
        assert!(reserved.is_empty(), "{reserved:?}");
    }

    #[test]
    fn allows_some_client_for_each_method() {
        // Act
        let unreachable: Vec<_> = METHODS
            .iter()
            .filter(|method| method.clients.is_empty())
            .map(|method| method.name)
            .collect();

        // Assert
        assert!(unreachable.is_empty(), "{unreachable:?}");
    }
}
