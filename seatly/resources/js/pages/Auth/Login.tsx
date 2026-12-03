// <Form> của Inertia: submit như form HTML nhưng không reload trang. Server trả lỗi validate
// → `errors.email` có câu lỗi, giữ nguyên dữ liệu đã nhập.
import { Form, Link } from '@inertiajs/react';

import { Field, submitClass } from '../../components/Field';
import AppLayout from '../../layouts/AppLayout';

export default function Login() {
    return (
        <AppLayout>
            <h1 className="mb-4 text-xl font-semibold">Đăng nhập</h1>
            <Form action="/login" method="post" resetOnError={['password']} className="flex flex-col gap-4">
                {({ errors, processing }) => (
                    <>
                        <Field label="Email" name="email" type="email" autoComplete="email" error={errors.email} />
                        <Field
                            label="Mật khẩu"
                            name="password"
                            type="password"
                            autoComplete="current-password"
                            error={errors.password}
                        />
                        <button type="submit" disabled={processing} className={submitClass}>
                            {processing ? 'Đang đăng nhập…' : 'Đăng nhập'}
                        </button>
                    </>
                )}
            </Form>
            <p className="mt-4 text-sm text-gray-600">
                Chưa có tài khoản?{' '}
                <Link href="/register" className="underline">
                    Đăng ký
                </Link>
            </p>
        </AppLayout>
    );
}
