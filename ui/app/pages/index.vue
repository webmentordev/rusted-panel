<template>
    <section class="py-6">
        <h1 class="text-2xl font-bold text-gray-900 mb-6">Servers List</h1>
        <div v-if="status === 'pending'" class="flex items-center gap-2 text-gray-500">
            <svg class="animate-spin h-5 w-5" viewBox="0 0 24 24" fill="none">
                <circle class="opacity-25" cx="12" cy="12" r="10" stroke="currentColor" stroke-width="4" />
                <path class="opacity-75" fill="currentColor" d="M4 12a8 8 0 018-8v4a4 4 0 00-4 4H4z" />
            </svg>
            Loading ...
        </div>
        <div v-else-if="error" class="rounded-lg border border-red-200 bg-red-50 px-4 py-3 text-red-700">
            Failed to load servers: {{ error.message }}
        </div>
        <div v-else-if="!servers?.length"
            class="rounded-lg border border-dashed border-gray-300 px-4 py-8 text-center text-gray-500">
            No servers found.
        </div>
        <div v-else class="space-y-3">
            <div v-for="server in servers" :key="server.server_id"
                class="group flex items-center justify-between w-full rounded-lg border border-gray-200 bg-white px-4 py-3 shadow-sm transition hover:border-blue-400 hover:shadow-md">
                <div class="flex flex-col">
                    <div class="flex items-center gap-2">
                        <span class="text-xs uppercase tracking-wide text-gray-400">App Name</span>
                        <Icon name="svg-spinners:pulse-3" class="text-green-500" />
                    </div>
                    <strong class="text-gray-900">{{ server.app_name }}</strong>
                </div>

                <div class="flex flex-col text-right">
                    <span class="text-xs uppercase tracking-wide text-gray-400">Server ID</span>
                    <code class="text-sm text-gray-600">{{ server.server_id }}</code>
                </div>

                <div class="flex items-center gap-3">
                    <NuxtLink :to="`/servers/${server.app_id}/files-manager`"
                        class="flex items-center bg-black text-white py-1 px-2 rounded-md">
                        <Icon name="withicons-skeuo:folder" />
                        <span class="ml-1 text-sm">Files Manager</span>
                    </NuxtLink>
                    <NuxtLink :to="`/servers/${server.app_id}/console`"
                        class="flex items-center bg-black text-white py-1 px-2 rounded-md">
                        <Icon name="material-icon-theme:console" />
                        <span class="ml-1 text-sm">Console</span>
                    </NuxtLink>
                </div>
            </div>
        </div>
    </section>
</template>

<script setup>
const api = useRuntimeConfig().public.apiUrl ?? '';
const { data, status, error } = await useFetch(`${api}/api/servers`);
const servers = computed(() => data.value?.servers ?? []);
</script>