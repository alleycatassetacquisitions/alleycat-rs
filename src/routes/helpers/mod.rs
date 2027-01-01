pub(super) mod errors;
pub(super) mod pagination;
pub(super) mod protobuf;
pub(super) mod timestamp;

/// The server trims leading and trailing whitespace before validation and saving.
/// The remaining name must contain 1–255 printable ASCII characters (space through ~).
/// The name cannot contain `/ ( ) " < > \ { }`.
#[derive(utoipa::ToSchema)]
#[schema(value_type = String)]
pub(super) struct DisplayName(());
