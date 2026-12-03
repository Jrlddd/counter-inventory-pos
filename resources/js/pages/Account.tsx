import { Form, Head, Link } from '@inertiajs/react';

type Mode = 'login' | 'register' | 'forgot' | 'reset' | 'verify';
type Props = { mode: Mode; status?: string; email?: string; localLogMail?: boolean; token?: string };
const screens = {
    login: { title: 'Sign in', action: '/login', button: 'Sign in' },
    register: { title: 'Create your shop', action: '/register', button: 'Create shop' },
    forgot: { title: 'Forgot your password?', action: '/forgot-password', button: 'Send reset link' },
    reset: { title: 'Set a new password', action: '/reset-password', button: 'Save password' },
    verify: { title: 'Verify your email', action: '/verify-email', button: 'Resend verification link' },
};

export default function Account({ mode, status, email = '', localLogMail = false, token = '' }: Props) {
    const screen = screens[mode];
    const newPassword = mode === 'register' || mode === 'reset';
    return (
        <main className="account-page">
            <Head title={screen.title} />
            <section className="account-card">
                <div className="wordmark">
                    <span className="brand-rule" />
                    <div>
                        <strong>Counter</strong>
                        <span>Inventory &amp; point of sale</span>
                    </div>
                </div>
                <h1>{screen.title}</h1>
                {mode === 'verify' && (
                    <p>
                        {localLogMail ? (
                            <>
                                Your local verification email is in the shop log. Run <code>npm run mail:link</code> in
                                a second project terminal, enter <strong>{email}</strong>, and open the link in this
                                browser.
                            </>
                        ) : (
                            <>
                                Open the verification link sent to <strong>{email}</strong> to access your shop.
                            </>
                        )}
                    </p>
                )}
                {status && (
                    <p className="success" role="status">
                        {status}
                    </p>
                )}
                <Form
                    key={mode}
                    action={screen.action}
                    method="post"
                    className="form-grid"
                    resetOnError={['password', 'password_confirmation']}
                >
                    {({ errors, processing }) => (
                        <>
                            {Object.keys(errors).length > 0 && (
                                <div role="alert" className="error">
                                    {Object.entries(errors).map(([field, message]) => (
                                        <p key={field}>{message}</p>
                                    ))}
                                </div>
                            )}
                            {mode === 'register' && (
                                <label>
                                    Shop name
                                    <input name="name" autoComplete="organization" maxLength={100} required />
                                </label>
                            )}
                            {mode !== 'verify' && (
                                <label>
                                    Email address
                                    <input
                                        type="email"
                                        name="email"
                                        autoComplete="username"
                                        defaultValue={email}
                                        readOnly={mode === 'reset'}
                                        maxLength={254}
                                        required
                                    />
                                </label>
                            )}
                            {(mode === 'login' || newPassword) && (
                                <label>
                                    {newPassword ? 'New password' : 'Password'}
                                    <input
                                        name="password"
                                        type="password"
                                        autoComplete={newPassword ? 'new-password' : 'current-password'}
                                        required
                                        minLength={newPassword ? 12 : undefined}
                                    />
                                    {newPassword && <span className="hint">Use at least 12 characters.</span>}
                                </label>
                            )}
                            {newPassword && (
                                <label>
                                    Confirm password
                                    <input
                                        name="password_confirmation"
                                        type="password"
                                        autoComplete="new-password"
                                        required
                                    />
                                </label>
                            )}
                            {mode === 'reset' && <input name="token" value={token} type="hidden" />}
                            <button className="primary" disabled={processing}>
                                {processing ? 'Please wait…' : screen.button}
                            </button>
                        </>
                    )}
                </Form>
                <div className="account-links">
                    {mode === 'login' && (
                        <>
                            <Link href="/forgot-password">Forgot password?</Link>
                            <Link href="/register">Create a shop</Link>
                        </>
                    )}
                    {mode === 'reset' && <Link href="/forgot-password">Request a new reset link</Link>}
                    {mode !== 'login' && mode !== 'verify' && <Link href="/login">Back to sign in</Link>}
                    {mode === 'verify' && (
                        <Form action="/logout" method="post">
                            {({ processing }) => <button disabled={processing}>Sign out</button>}
                        </Form>
                    )}
                </div>
            </section>
        </main>
    );
}
