import { renderToStaticMarkup } from 'react-dom/server';
import { expect, it } from 'vitest';
import { Field, MoneyInput, Button, Tabs } from './index';

it('keeps long input strings intact and connects validation feedback', () => {
    const html = renderToStaticMarkup(
        <Field label="Amount" error="Invalid">
            {(props) => <MoneyInput currency="IDR" defaultValue="9007199254740993.01" {...props} />}
        </Field>,
    );
    expect(html).toContain('value="9007199254740993.01"');
    expect(html).toContain('aria-invalid="true"');
    expect(html).toContain('inputMode="decimal"');
    const helper = html.match(/aria-describedby="([^"]+)"/)?.[1];
    expect(html).toContain('id="' + helper + '"');
    expect(html).toContain('role="alert"');
});
it('prevents repeated submissions while busy', () => {
    const html = renderToStaticMarkup(
        <Button busy type="submit">
            Save
        </Button>,
    );
    expect(html).toContain('disabled=""');
    expect(html).toContain('aria-busy="true"');
});
it('starts a tab group with one active panel', () => {
    const html = renderToStaticMarkup(
        <Tabs
            label="Scope"
            items={[
                { label: 'Company', content: 'A' },
                { label: 'Site', content: 'B' },
            ]}
        />,
    );
    expect(html.match(/aria-selected="true"/g)).toHaveLength(1);
    expect(html.match(/role="tabpanel"/g)).toHaveLength(2);
});
