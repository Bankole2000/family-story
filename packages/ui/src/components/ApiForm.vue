<script setup lang="ts">
import type { ApiFailure } from '../api-call';

/**
 * The frame shared by the forms (internal): title, error or success message, fields and
 * submit button. The api validates, so the browser's own validation is off.
 */
const props = defineProps<{
  title: string;
  submitLabel: string;
  pendingLabel: string;
  pending: boolean;
  failure: ApiFailure | null;
  /** Shown once the form has succeeded. */
  success?: string;
}>();

const emit = defineEmits<{ submit: [] }>();

function onSubmit() {
  if (!props.pending) emit('submit');
}
</script>

<template>
  <form class="fs-form" novalidate :aria-busy="pending" @submit.prevent="onSubmit">
    <h2 class="fs-form__title">{{ title }}</h2>
    <p v-if="failure" class="fs-form__error" role="alert">{{ failure.message }}</p>
    <p v-else-if="success" role="status">{{ success }}</p>
    <slot></slot>
    <button type="submit" :disabled="pending">{{ pending ? pendingLabel : submitLabel }}</button>
  </form>
</template>

<style scoped>
.fs-form {
  display: grid;
  gap: 1rem;
  max-width: 24rem;
  font-family: system-ui, sans-serif;
  line-height: 1.5;
}
.fs-form__title,
.fs-form p {
  margin: 0;
}
.fs-form__error {
  color: #b91c1c;
}
.fs-form button {
  padding: 0.5rem 1rem;
  font: inherit;
}
</style>
