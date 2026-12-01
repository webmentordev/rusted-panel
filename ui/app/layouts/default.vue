<template>
    <main class="max-w-3xl m-auto w-full py-3 px-4">
        <nav class="flex items-center gap-3 border-b border-gray-300 pb-3 mb-3">
            <NuxtLink to="/" class="bg-gray-100 py-1 px-2 rounded-sm hover:bg-gray-300">Servers</NuxtLink>
        </nav>
        <NuxtLoadingIndicator />
        <NuxtPage />
    </main>
</template>
