<script setup lang="ts">
import { onMounted, ref } from 'vue';
import { ApiStatus } from '@family-story/ui';
import { fetchApiStatusAt, type ApiStatusView } from '../api-status';
import { apiUrl } from '../config';

const props = withDefaults(defineProps<{ baseUrl?: string }>(), { baseUrl: apiUrl });

const state = ref<ApiStatusView | null>(null);

onMounted(async () => {
  state.value = await fetchApiStatusAt(props.baseUrl);
});
</script>

<template>
  <main class="fs-start">
    <h1>Family Story</h1>
    <ApiStatus
      v-if="state"
      :status="state.status"
      :checks="state.checks"
      :version="state.version"
    />
    <p v-else role="status">Checking the API…</p>
  </main>
</template>

<style scoped>
.fs-start {
  font-family: system-ui, sans-serif;
  max-width: 40rem;
  margin: 2rem auto;
  padding: 0 1rem;
}
</style>
