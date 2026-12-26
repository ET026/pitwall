import { Form, Link, usePage } from '@inertiajs/react';

import AuthPage from '../../components/AuthPage';
import SubmitButton from '../../components/SubmitButton';
import TextField from '../../components/TextField';

export default function Login() {
    const { props, flash } = usePage();
    const registeredEmail = flash.registered_email;

    return (
        <AuthPage title="Log in">
            {registeredEmail !== undefined && (
                <p role="status" className="rounded-md bg-[#1b1b18]/5 px-4 py-3 text-sm leading-6 dark:bg-[#EDEDEC]/10">
                    You can now log in as {registeredEmail}. If you already had an account, nothing changed: use the
                    password you had.
                </p>
            )}

            <Form action="/login" method="post" resetOnError={['password']} className="flex flex-col gap-4">
                {({ errors, processing }) => (
                    <>
                        <TextField
                            label="Email address"
                            name="email"
                            type="email"
                            autoComplete="username"
                            defaultValue={registeredEmail}
                            required
                            error={errors.email}
                        />
                        <TextField
                            label="Password"
                            name="password"
                            type="password"
                            autoComplete="current-password"
                            required
                            error={errors.password}
                        />
                        <label className="flex items-center gap-2 text-sm">
                            <input type="checkbox" name="remember" />
                            Remember me
                        </label>
                        <SubmitButton processing={processing}>Log in</SubmitButton>
                    </>
                )}
            </Form>

            {props.registration_open === true && (
                <p className="text-sm">
                    No account yet?{' '}
                    <Link href="/register" className="underline">
                        Register
                    </Link>
                </p>
            )}
        </AuthPage>
    );
}
