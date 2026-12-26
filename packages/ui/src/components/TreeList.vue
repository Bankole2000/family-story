<script setup lang="ts">
import type { Tree } from '@family-story/api-contract';
import { onMounted, ref } from 'vue';
import { useApi } from '../api';
import { useApiCall } from '../api-call';
import FictionalBadge from './FictionalBadge.vue';

/** The trees the member owns or belongs to, with their role in each. */
const emit = defineEmits<{ 'open-tree': [treeId: string] }>();

const ROLES: Record<Tree['role'], string> = {
  owner: 'Owner',
  contributor: 'Contributor',
  viewer: 'Viewer',
};

const api = useApi();
const { failure, run } = useApiCall();
/** Null until the trees have loaded. */
const trees = ref<Tree[] | null>(null);

async function load() {
  const result = await run(() => api.GET('/v1/trees'));
  if (result.ok) trees.value = result.data.trees;
}

onMounted(load);
</script>

<template>
  <section class="fs-tree-list">
    <h2 class="fs-tree-list__title">Your trees</h2>
    <template v-if="failure">
      <p class="fs-tree-list__error" role="alert">{{ failure.message }}</p>
      <button type="button" @click="load">Try again</button>
    </template>
    <p v-else-if="!trees" role="status">Loading your trees…</p>
    <p v-else-if="!trees.length">You have no trees yet. Create one to get started.</p>
    <ul v-else class="fs-tree-list__trees">
      <li v-for="tree in trees" :key="tree.id" class="fs-tree-list__tree">
        <button type="button" @click="emit('open-tree', tree.id)">{{ tree.name }}</button>
        <span class="fs-tree-list__role">{{ ROLES[tree.role] }}</span>
        <FictionalBadge v-if="tree.fictional" />
      </li>
    </ul>
  </section>
</template>

<style scoped>
.fs-tree-list {
  font-family: system-ui, sans-serif;
  line-height: 1.5;
}
.fs-tree-list__title {
  margin: 0 0 0.5rem;
}
.fs-tree-list__trees {
  display: grid;
  gap: 0.5rem;
  margin: 0;
  padding: 0;
  list-style: none;
}
.fs-tree-list__tree {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 0.5rem;
}
.fs-tree-list button {
  padding: 0.5rem 1rem;
  font: inherit;
  text-align: start;
  overflow-wrap: anywhere;
}
.fs-tree-list__role {
  color: #4b5563;
}
.fs-tree-list__error {
  color: #b91c1c;
}
</style>
