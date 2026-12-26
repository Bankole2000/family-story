<script setup lang="ts">
import type { Account } from '@family-story/api-contract';
import { ref } from 'vue';
import { useApi } from '../api';
import { useApiCall } from '../api-call';
import ApiForm from './ApiForm.vue';
import FormField from './FormField.vue';

/** Creates an account and signs it in; `google` takes the platform's Google button. */
const emit = defineEmits<{ 'signed-in': [account: Account] }>();
defineSlots<{ google?(): unknown }>();

const api = useApi();
const { pending, failure, run } = useApiCall();
const displayName = ref('');
const email = ref('');
const password = ref('');
const success = ref('');

async function submit() {
  success.value = '';
  const result = await run(() =>
    api.POST('/v1/auth/signup', {
      body: {
        display_name: displayName.value,
        email: email.value,
        password: password.value,
        session: api.session,
      },
    }),
  );
  if (!result.ok) return;
  success.value = `Signed in as ${result.data.account.display_name}.`;
  emit('signed-in', result.data.account);
}
</script>

<template>
  <div>
    <ApiForm
      title="Create an account"
      submit-label="Sign up"
      pending-label="Creating your account…"
      :pending="pending"
      :failure="failure"
      :success="success"
      @submit="submit"
    >
      <FormField
        v-model="displayName"
        label="Your name"
        name="display_name"
        autocomplete="name"
        :error="failure?.fields.display_name"
      />
      <FormField
        v-model="email"
        label="Email"
        name="email"
        type="email"
        autocomplete="username"
        :error="failure?.fields.email"
      />
      <FormField
        v-model="password"
        label="Password"
        name="password"
        type="password"
        autocomplete="new-password"
        :error="failure?.fields.password"
      />
    </ApiForm>
    <div v-if="$slots.google" class="fs-google"><slot name="google"></slot></div>
  </div>
</template>

<style scoped>
.fs-google {
  margin-top: 1rem;
}
</style>
