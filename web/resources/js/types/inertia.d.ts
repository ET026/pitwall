import '@inertiajs/core';

declare module '@inertiajs/core' {
    export interface InertiaConfig {
        // What `HandleInertiaRequests` shares. The error page leaves out a prop that failed to load.
        sharedPageProps: {
            auth?: { user: { name: string } | null };
            registration_open?: boolean;
            status?: string | null;
        };
        flashDataType: {
            registered_email?: string;
        };
    }
}
