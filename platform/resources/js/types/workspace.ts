export type View = 'overview' | 'organization' | 'access';
export type Role = 'reader' | 'delegator' | 'manager';
export type Company = { id: string; code: string; name: string; timezone: string; currency: string };
export type Unit = {
    code: string;
    name: string;
    kind: 'business_unit' | 'site' | 'warehouse' | 'department';
    depth: number;
    lock_version: number;
};
export type WorkspaceProps = {
    name: string;
    selector: string;
    account: string;
    navigation: View[];
    view: View;
    companies: Company[];
    current: string | null;
    units: Unit[];
    q: string;
    sort: string;
    page: number;
    pages: number;
    total: number;
    delegation: { site: string | null; roles: Role[] }[];
    assignments: { site: string | null; user: string; role: Role }[] | null;
};
