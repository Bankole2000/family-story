<script setup lang="ts">
import { useId } from 'vue';

/** A labelled text input with its error next to it (internal). */
withDefaults(
  defineProps<{
    label: string;
    /** The api's field name. */
    name: string;
    type?: 'text' | 'email' | 'password';
    autocomplete?: string;
    error?: string;
  }>(),
  { type: 'text', autocomplete: 'off', error: undefined },
);

const value = defineModel<string>({ required: true });
const id = useId();
</script>

<template>
  <div class="fs-field">
    <label :for="id">{{ label }}</label>
    <input
      :id="id"
      v-model="value"
      :name="name"
      :type="type"
      :autocomplete="autocomplete"
      :aria-invalid="error ? 'true' : undefined"
      :aria-describedby="error ? `${id}-error` : undefined"
    />
    <p v-if="error" :id="`${id}-error`" class="fs-field__error">{{ error }}</p>
  </div>
</template>

<style scoped>
.fs-field {
  display: grid;
  gap: 0.25rem;
}
.fs-field input {
  padding: 0.5rem;
  font: inherit;
}
.fs-field__error {
  margin: 0;
  color: #b91c1c;
}
</style>
