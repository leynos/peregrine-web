//! The application-owned request context.
//!
//! Only `Sync` data belongs here. A resource borrows the context across the
//! port await, so a non-`Sync` field would make every responder future
//! non-`Send`. The tenant and user arrive from a verified principal, never
//! straight from an untrusted header.

/// A tenant identifier.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct TenantId(String);

impl TenantId {
    /// Creates a tenant identifier from its text.
    #[must_use]
    pub fn new(value: impl Into<String>) -> Self { Self(value.into()) }
}

/// A user identifier.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct UserId(String);

impl UserId {
    /// Creates a user identifier from its text.
    #[must_use]
    pub fn new(value: impl Into<String>) -> Self { Self(value.into()) }

    /// Returns the identifier text.
    #[must_use]
    pub fn as_str(&self) -> &str { &self.0 }
}

/// The authenticated caller's tenant and user.
///
/// The use case receives this value after the adapter has verified the
/// principal. A non-HTTP caller constructs its own context from its own trusted
/// inputs; correlation and untrusted tenant headers never appear here.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RequestContext {
    /// The tenant the caller acts for.
    tenant: TenantId,
    /// The authenticated user.
    user: UserId,
}

impl RequestContext {
    /// Creates a context for one authenticated caller.
    #[must_use]
    pub const fn new(tenant: TenantId, user: UserId) -> Self { Self { tenant, user } }

    /// Returns the tenant the caller acts for.
    #[must_use]
    pub const fn tenant(&self) -> &TenantId { &self.tenant }

    /// Returns the authenticated user.
    #[must_use]
    pub const fn user(&self) -> &UserId { &self.user }
}
