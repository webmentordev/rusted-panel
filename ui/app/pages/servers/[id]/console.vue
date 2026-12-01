<template>
    <section>
        <h1 class="text-2xl font-bold text-gray-900 mb-6">Server Console</h1>
        <h1>Files manager: {{ server_id }}</h1>
        {{ api }}
    </section>
</template>

<script setup>
const api = useRuntimeConfig().public.apiUrl ?? '';
const server_id = useRoute().params.id;
</script>