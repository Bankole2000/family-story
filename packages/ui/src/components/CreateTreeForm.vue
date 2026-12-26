<script setup lang="ts">
import type { Tree } from '@family-story/api-contract';
import { ref } from 'vue';
import { useApi } from '../api';
import { useApiCall } from '../api-call';
import ApiForm from './ApiForm.vue';
import FormField from './FormField.vue';

/** Creates a tree, of a real family or of fictional characters. */
const emit = defineEmits<{ created: [tree: Tree] }>();

const api = useApi();
const { pending, failure, run } = useApiCall();
const name = ref('');
const fictional = ref(false);
const success = ref('');

async function submit() {
  success.value = '';
  const result = await run(() =>
    api.POST('/v1/trees', { body: { name: name.value, fictional: fictional.value } }),
  );
  if (!result.ok) return;
  success.value = `Created ${result.data.name}.`;
  name.value = '';
  fictional.value = false;
  emit('created', result.data);
}
</script>

<template>
  <ApiForm
    title="Create a tree"
    submit-label="Create tree"
    pending-label="Creating the tree…"
    :pending="pending"
    :failure="failure"
    :success="success"
    @submit="submit"
  >
    <FormField v-model="name" label="Tree name" name="name" :error="failure?.fields.name" />
    <label>
      <input v-model="fictional" type="checkbox" name="fictional" />
      This is a tree of fictional characters
    </label>
  </ApiForm>
</template>
