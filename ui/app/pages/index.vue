<template>
    <section>
        <h1>Welcome back!</h1>
        {{ api }}
    </section>
</template>

<script setup>
const api = useRuntimeConfig().public.apiUrl;
</script>