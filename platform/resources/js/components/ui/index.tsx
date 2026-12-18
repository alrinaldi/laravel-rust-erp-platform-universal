import { useId, useState, useRef, useLayoutEffect, type ComponentProps, type ReactNode } from 'react';
import { Link as InertiaLink } from '@inertiajs/react';
import { Icon, type SymbolName } from './Icon';
import type { Translator } from '../../lib/i18n';

type Children = { children: ReactNode };
export function Button({
    busy,
    variant = 'primary',
    className = '',
    disabled,
    children,
    ...props
}: ComponentProps<'button'> & { busy?: boolean; variant?: 'primary' | 'plain' | 'danger' }) {
    return (
        <button
            type="button"
            {...props}
            disabled={busy || disabled}
            aria-busy={busy}
            className={`btn btn-${variant} ${className}`}
        >
            {busy && (
                <span
                    aria-hidden="true"
                    className="size-4 animate-spin rounded-full border-2 border-current border-t-transparent"
                />
            )}
            {children}
        </button>
    );
}
export function IconButton({ icon, label, ...props }: { icon: SymbolName; label: string } & ComponentProps<'button'>) {
    return (
        <button type="button" aria-label={label} title={label} {...props}>
            <Icon name={icon} />
        </button>
    );
}
export function Link(props: ComponentProps<typeof InertiaLink>) {
    return (
        <InertiaLink className="inline-flex items-center gap-2 font-semibold text-primary hover:underline" {...props} />
    );
}
export function Alert({ children }: Children) {
    return (
        <p role="alert" className="rounded-md bg-red-50 p-3 text-sm text-danger">
            {children}
        </p>
    );
}
export function Toast({ children }: Children) {
    return (
        <p role="status" className="rounded-md bg-emerald-50 p-3 text-sm text-success">
            {children}
        </p>
    );
}
export function Badge({ children }: Children) {
    return (
        <span className="rounded-md bg-surface-muted px-2 py-1 text-xs font-semibold text-text-muted tabular-nums">
            {children}
        </span>
    );
}
export function EmptyState({ children }: Children) {
    return <p className="px-5 py-12 text-center text-sm text-text-muted">{children}</p>;
}
export function LoadingState({ children }: Children) {
    return (
        <p role="status" className="p-6 text-center text-text-muted">
            {children}
        </p>
    );
}
export const ErrorState = Alert;

type Control = { id: string; 'aria-invalid': boolean; 'aria-describedby'?: string };
export function Field({
    label,
    error,
    hint,
    children,
}: {
    label: string;
    error?: string;
    hint?: string;
    children: (props: Control) => ReactNode;
}) {
    const id = useId();
    return (
        <div className="grid min-w-0 gap-1.5 text-sm">
            <label className="font-semibold" htmlFor={id}>
                {label}
            </label>
            {children({
                id,
                'aria-invalid': Boolean(error),
                'aria-describedby': error || hint ? id + '-help' : undefined,
            })}
            {(hint || error) && (
                <span
                    id={id + '-help'}
                    className={error ? 'text-danger' : 'text-text-muted'}
                    role={error ? 'alert' : undefined}
                >
                    {error || hint}
                </span>
            )}
        </div>
    );
}
type Input = Omit<ComponentProps<'input'>, 'value' | 'defaultValue'> & { value?: string; defaultValue?: string };
export function TextInput(props: Input) {
    return <input className="control" {...props} />;
}
export function NumberInput(props: Input) {
    return <TextInput {...props} type="text" inputMode="decimal" />;
}
export function MoneyInput({ currency, ...props }: Input & { currency: string }) {
    return (
        <div className="flex items-center gap-2 tabular-nums">
            <NumberInput {...props} />
            <span>{currency}</span>
        </div>
    );
}
export function DateInput(props: Input) {
    return <TextInput {...props} type="date" />;
}
export function Select(props: ComponentProps<'select'>) {
    return <select className="control" {...props} />;
}
export function Combobox({ options, ...props }: Input & { options: string[] }) {
    const id = useId();
    return (
        <>
            <TextInput {...props} list={id} />
            <datalist id={id}>
                {options.map((value) => (
                    <option key={value} value={value} />
                ))}
            </datalist>
        </>
    );
}
export function Checkbox(props: Input) {
    return <input className="size-4 accent-primary" {...props} type="checkbox" />;
}
export function Radio(props: Input) {
    return <input className="size-4 accent-primary" {...props} type="radio" />;
}
export function Textarea(props: ComponentProps<'textarea'>) {
    return <textarea className="control" {...props} />;
}
export function FormSection({ title, children }: Children & { title: string }) {
    return (
        <fieldset className="grid min-w-0 gap-4">
            <legend className="mb-5 text-lg font-bold">{title}</legend>
            {children}
        </fieldset>
    );
}
export function FormActions({ children }: Children) {
    return <div className="flex flex-wrap justify-end gap-3">{children}</div>;
}
export function FilterBar({ children }: Children) {
    return <div className="flex flex-wrap items-center gap-3 p-4 sm:px-6">{children}</div>;
}
export function DataTable({
    label,
    headers,
    children,
    empty,
    busy,
    error,
    t,
}: Children & { label: string; headers: string[]; empty?: string; busy?: boolean; error?: string; t: Translator }) {
    if (error) return <ErrorState>{error}</ErrorState>;
    if (busy) return <LoadingState>{t('loading')}</LoadingState>;
    if (empty) return <EmptyState>{empty}</EmptyState>;
    return (
        <table aria-label={label} className="data-table">
            <thead>
                <tr>
                    {headers.map((h) => (
                        <th scope="col" key={h}>
                            {h}
                        </th>
                    ))}
                </tr>
            </thead>
            <tbody>{children}</tbody>
        </table>
    );
}
export function Pagination({
    page,
    pages,
    href,
    t,
}: {
    page: number;
    pages: number;
    href: (page: number) => string;
    t: Translator;
}) {
    if (pages <= 1) return null;
    return (
        <nav
            aria-label={t('pageNumber', { page, pages })}
            className="flex flex-wrap justify-between gap-2 border-t border-line p-4 text-sm"
        >
            {page > 1 ? <Link href={href(page - 1)}>{t('previous')}</Link> : <span />}
            <span>{t('pageNumber', { page, pages })}</span>
            {page < pages ? <Link href={href(page + 1)}>{t('next')}</Link> : <span />}
        </nav>
    );
}
export function Dialog({
    title,
    onClose,
    t,
    children,
}: Children & { title: string; onClose: () => void; t: Translator }) {
    const ref = useRef<HTMLDialogElement>(null);
    const id = useId();
    useLayoutEffect(() => {
        const el = ref.current!;
        const trigger = document.activeElement;
        el.showModal();
        return () => {
            el.close();
            if (trigger instanceof HTMLElement) trigger.focus();
        };
    }, []);
    return (
        <dialog
            ref={ref}
            aria-labelledby={id}
            onCancel={onClose}
            className="m-auto max-h-[85dvh] w-[min(28rem,92vw)] rounded-2xl bg-surface p-6 text-text shadow-xl backdrop:bg-slate-950/45"
        >
            <div className="mb-5 flex items-center justify-between gap-4">
                <h2 id={id} className="text-xl font-bold">
                    {title}
                </h2>
                <IconButton
                    icon="close"
                    label={t('close')}
                    className="rounded-md p-2 hover:bg-surface-muted"
                    onClick={onClose}
                />
            </div>
            {children}
        </dialog>
    );
}
export function ConfirmDialog({
    onConfirm,
    onClose,
    t,
    title,
    children,
}: Children & { onConfirm: () => void; onClose: () => void; t: Translator; title: string }) {
    return (
        <Dialog title={title} onClose={onClose} t={t}>
            <div className="mb-6 wrap-anywhere">{children}</div>
            <FormActions>
                <Button onClick={onClose} variant="plain">
                    {t('cancel')}
                </Button>
                <Button variant="danger" onClick={onConfirm}>
                    {t('revoke')}
                </Button>
            </FormActions>
        </Dialog>
    );
}

export function Tabs({ label, items }: { label: string; items: { label: string; content: ReactNode }[] }) {
    const [index, setIndex] = useState(0);
    const prefix = useId();
    const active = Math.min(index, items.length - 1);
    if (!items.length) return null;
    return (
        <>
            <div role="tablist" aria-label={label} className="flex gap-2 border-b border-line">
                {items.map((item, i) => (
                    <button
                        key={item.label}
                        type="button"
                        role="tab"
                        id={prefix + '-tab-' + i}
                        tabIndex={i === active ? 0 : -1}
                        aria-selected={i === active}
                        aria-controls={prefix + '-panel-' + i}
                        className="border-b-2 border-transparent px-3 py-3 text-sm font-semibold aria-selected:border-primary aria-selected:text-primary"
                        onClick={() => setIndex(i)}
                        onKeyDown={(event) => {
                            const next: Partial<Record<string, number>> = {
                                ArrowRight: (i + 1) % items.length,
                                ArrowLeft: (i + items.length - 1) % items.length,
                                Home: 0,
                                End: items.length - 1,
                            };
                            const target = next[event.key];
                            if (target === undefined) return;
                            event.preventDefault();
                            setIndex(target);
                            document.getElementById(prefix + '-tab-' + target)?.focus();
                        }}
                    >
                        {item.label}
                    </button>
                ))}
            </div>
            {items.map((item, i) => (
                <div
                    key={item.label}
                    role="tabpanel"
                    id={prefix + '-panel-' + i}
                    aria-labelledby={prefix + '-tab-' + i}
                    tabIndex={0}
                    hidden={i !== active}
                >
                    {item.content}
                </div>
            ))}
        </>
    );
}
