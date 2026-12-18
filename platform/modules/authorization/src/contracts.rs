// SPDX-License-Identifier: AGPL-3.0-or-later
pub use crate::assignments::{Assignment, Directory, change, directory, operator_change};
use uuid::Uuid;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Permission {
    ReadDirectory,
    AssignRoles,
    ReviewRoles,
    ChangeSettings,
}
impl Permission {
    pub const fn code(self) -> &'static str {
        match self {
            Self::ReadDirectory => "organization.units.read",
            Self::AssignRoles => "iam.roles.assign",
            Self::ChangeSettings => "cfg.settings.change",
            Self::ReviewRoles => "iam.roles.read",
        }
    }
}

enum Duty {
    Browse,
    Delegate,
    Review,
    Configure,
}
impl Duty {
    fn permissions(&self) -> &'static [Permission] {
        match self {
            Self::Browse => &[Permission::ReadDirectory],
            Self::Delegate => &[Permission::AssignRoles],
            Self::Configure => &[Permission::ChangeSettings],
            Self::Review => &[Permission::ReviewRoles],
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Role {
    Reader,
    Delegator,
    Manager,
    Configurator,
}
impl Role {
    pub const ALL: [Self; 4] = [Self::Reader, Self::Delegator, Self::Manager, Self::Configurator];
    pub fn parse(code: &str) -> laravel::Result<Self> {
        Self::ALL
            .into_iter()
            .find(|r| r.code() == code)
            .ok_or_else(|| laravel::abort(422))
    }
    pub const fn code(self) -> &'static str {
        match self {
            Self::Reader => "reader",
            Self::Delegator => "delegator",
            Self::Manager => "manager",
            Self::Configurator => "configurator",
        }
    }
    fn duties(self) -> &'static [Duty] {
        match self {
            Self::Reader => &[Duty::Browse],
            Self::Delegator => &[Duty::Browse, Duty::Delegate],
            Self::Configurator => &[Duty::Browse, Duty::Configure],
            Self::Manager => &[Duty::Browse, Duty::Delegate, Duty::Review],
        }
    }
    pub(crate) fn permissions(self) -> impl Iterator<Item = Permission> {
        self.duties().iter().flat_map(Duty::permissions).copied()
    }
}

#[derive(Clone, Copy)]
pub struct Actor {
    pub user: u64,
    pub verified: bool,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Scope {
    pub company: Uuid,
    pub site: Option<Uuid>,
}

pub struct Policy {
    pub(crate) verified: bool,
    pub(crate) grants: Vec<(Scope, Role)>,
}
impl Policy {
    pub fn can(&self, permission: Permission, scope: Scope) -> bool {
        (self.verified || permission == Permission::ReadDirectory)
            && self.grants.iter().any(|(s, r)| {
                s.company == scope.company
                    && (s.site.is_none() || s.site == scope.site)
                    && r.permissions().any(|p| p == permission)
            })
    }
    pub fn can_delegate(&self, role: Role, scope: Scope) -> bool {
        (role != Role::Configurator || scope.site.is_none())
            && self.can(Permission::AssignRoles, scope)
            && role.permissions().all(|p| self.can(p, scope))
    }
}
pub use crate::assignments::policy;
