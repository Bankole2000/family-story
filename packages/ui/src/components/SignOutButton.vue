<script setup lang="ts">
import { useApi } from '../api';
import { useApiCall } from '../api-call';

/** Ends this session. The app clears its private data and navigates on `signed-out`. */
const emit = defineEmits<{ 'signed-out': [] }>();

const api = useApi();
const { pending, failure, run } = useApiCall();

async function signOut() {
  const result = await run(() => api.POST('/v1/auth/signout'));
  if (!result.ok) {
    if (result.failure.code !== 'unauthenticated') return;
    // The session had already ended: the member is signed out all the same.
    failure.value = null;
  }
  emit('signed-out');
}
</script>

<template>
  <div class="fs-sign-out">
    <button type="button" :disabled="pending" @click="signOut">
      {{ pending ? 'Signing out…' : 'Sign out' }}
    </button>
    <p v-if="failure" class="fs-sign-out__error" role="alert">{{ failure.message }}</p>
  </div>
</template>

<style scoped>
.fs-sign-out {
  font-family: system-ui, sans-serif;
}
.fs-sign-out button {
  padding: 0.5rem 1rem;
  font: inherit;
}
.fs-sign-out__error {
  margin: 0.25rem 0 0;
  color: #b91c1c;
}
</style>
