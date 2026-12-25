<script setup lang="ts">
import type { Person } from './data';

defineProps<{ people: Person[]; timings: Record<string, string>; title: string; note?: string }>();
const dataset = defineModel<'sample' | '500'>('dataset', { required: true });
const showNonFamily = defineModel<boolean>('showNonFamily', { required: true });
const centreId = defineModel<string>('centreId', { required: true });
defineEmits<{ addChild: [] }>();
</script>

<template>
  <header class="controls">
    <a href="#/">All candidates</a>
    <strong>{{ title }}</strong>
    <label>
      Tree
      <select v-model="dataset">
        <option value="sample">Sample (4 generations)</option>
        <option value="500">500 people</option>
      </select>
    </label>
    <label><input v-model="showNonFamily" type="checkbox" /> Friends and pets</label>
    <label>
      Centre on
      <select v-model="centreId">
        <option v-for="p in people" :key="p.id" :value="p.id">{{ p.name }}</option>
      </select>
    </label>
    <button type="button" @click="$emit('addChild')">Add a child (re-layout)</button>
    <span v-for="(v, k) in timings" :key="k" class="timing">{{ k }}: {{ v }}</span>
    <small v-if="note">{{ note }}</small>
  </header>
</template>

<style>
.controls {
  display: flex;
  flex-wrap: wrap;
  gap: 0.75rem;
  align-items: center;
  padding: 0.5rem;
  font: 14px system-ui, sans-serif;
  border-bottom: 1px solid #ccc;
}
.timing {
  font-family: ui-monospace, monospace;
  background: #f3f3f3;
  padding: 0 0.3rem;
}
</style>
