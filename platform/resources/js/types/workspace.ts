import type { Locale } from '../lib/i18n';
export type View = 'overview' | 'organization' | 'access' | 'settings';
export type Role = 'reader' | 'delegator' | 'manager' | 'configurator' | 'archivist';
export type Company = {
    id: string;
    code: string;
    name: string;
    locale: Locale | null;
    lock_version: number;
    timezone: string;
    currency: string;
};
export type Unit = {
    code: string;
    name: string;
    kind: 'business_unit' | 'site' | 'warehouse' | 'department';
    depth: number;
    lock_version: number;
};
export type WorkspaceProps = {
    can_manage_documents: boolean;
    name: string;
    selector: string;
    account: string;
    locale: Locale;
    business_date: string | null;
    settings: {
        tenant_locale: Locale;
        zones: string[];
        currencies: string[];
        example: string | null;
        policy: {
            code: string;
            minor_units: number;
            lock_version: number;
            rounding_mode: 'half_up' | 'half_even' | 'half_down' | 'up' | 'down' | 'floor' | 'ceiling';
        } | null;
    } | null;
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
