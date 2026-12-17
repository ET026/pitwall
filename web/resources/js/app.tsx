import '../css/app.css';
import { createInertiaApp, router } from '@inertiajs/react';

import AppLayout from './layouts/AppLayout';

void createInertiaApp({
    serverHead: true,
    layout: () => AppLayout,
    progress: {
        color: '#F53003',
    },
});

if (import.meta.env.DEV && typeof document !== 'undefined') {
    document.addEventListener('laravel:restarted', (event) => {
        event.preventDefault();
        router.reload();
    });
}
