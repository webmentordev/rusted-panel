<template>
    <section>
        <h1>Files manager: {{ server_id }}</h1>
        {{ api }}
    </section>
</template>

<script setup>
const api = useRuntimeConfig().public.apiUrl ?? '';
const server_id = useRoute().params.id;
</script>