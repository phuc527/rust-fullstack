import { Form, Link } from '@inertiajs/react';

import { Field, submitClass } from '../../components/Field';
import AppLayout from '../../layouts/AppLayout';

export default function Register() {
    return (
        <AppLayout>
            <h1 className="mb-4 text-xl font-semibold">Đăng ký</h1>
            <Form
                action="/register"
                method="post"
                resetOnError={['password', 'password_confirmation']}
                className="flex flex-col gap-4"
            >
                {({ errors, processing }) => (
                    <>
                        <Field label="Tên" name="name" autoComplete="name" error={errors.name} />
                        <Field label="Email" name="email" type="email" autoComplete="email" error={errors.email} />
                        <Field
                            label="Mật khẩu"
                            name="password"
                            type="password"
                            autoComplete="new-password"
                            error={errors.password}
                        />
                        <Field
                            label="Nhập lại mật khẩu"
                            name="password_confirmation"
                            type="password"
                            autoComplete="new-password"
                        />
                        <button type="submit" disabled={processing} className={submitClass}>
                            {processing ? 'Đang tạo tài khoản…' : 'Đăng ký'}
                        </button>
                    </>
                )}
            </Form>
            <p className="mt-4 text-sm text-gray-600">
                Đã có tài khoản?{' '}
                <Link href="/login" className="underline">
                    Đăng nhập
                </Link>
            </p>
        </AppLayout>
    );
}
