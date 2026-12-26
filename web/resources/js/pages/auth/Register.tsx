import { Form, Link, usePage } from '@inertiajs/react';

import AuthPage from '../../components/AuthPage';
import SubmitButton from '../../components/SubmitButton';
import TextField from '../../components/TextField';

export default function Register() {
    const { registration_open: open } = usePage().props;

    if (open !== true) {
        return (
            <AuthPage title="Registration is closed">
                <p className="leading-7">
                    New players can&rsquo;t register on this Pitwall right now.{' '}
                    <Link href="/login" className="underline">
                        Log in
                    </Link>{' '}
                    if you already have an account.
                </p>
            </AuthPage>
        );
    }

    return (
        <AuthPage title="Register">
            <Form
                action="/register"
                method="post"
                resetOnError={['password', 'password_confirmation']}
                className="flex flex-col gap-4"
            >
                {({ errors, processing }) => (
                    <>
                        <TextField
                            label="Name"
                            name="name"
                            autoComplete="name"
                            maxLength={255}
                            required
                            error={errors.name}
                        />
                        <TextField
                            label="Email address"
                            name="email"
                            type="email"
                            autoComplete="username"
                            maxLength={255}
                            required
                            error={errors.email}
                        />
                        <TextField
                            label="Password (at least 8 characters)"
                            name="password"
                            type="password"
                            autoComplete="new-password"
                            minLength={8}
                            required
                            error={errors.password}
                        />
                        <TextField
                            label="Repeat password"
                            name="password_confirmation"
                            type="password"
                            autoComplete="new-password"
                            required
                            error={errors.password_confirmation}
                        />
                        <SubmitButton processing={processing}>Register</SubmitButton>
                    </>
                )}
            </Form>

            <p className="text-sm">
                Already have an account?{' '}
                <Link href="/login" className="underline">
                    Log in
                </Link>
            </p>
        </AuthPage>
    );
}
