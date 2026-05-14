<script setup lang="ts">
defineProps<{
  status: 'ok' | 'error' | 'unknown'
}>()
</script>

<template>
  <span class="status-badge" :style="{ '--dot-color': status === 'ok' ? '#22c55e' : status === 'error' ? '#ef4444' : '#a3a3a3' }">
    <span class="dot"></span>
    {{ status === 'ok' ? 'Connected' : status === 'error' ? 'Disconnected' : 'Checking...' }}
  </span>
</template>
