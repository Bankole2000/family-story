<script setup lang="ts">
import { computed } from 'vue';

/**
 * Shows whether the api and its dependencies are working (M0 wave contract, plan #13).
 * The state is always written out in text, so it never depends on color alone.
 */
export type ApiStatusState = 'ok' | 'degraded' | 'unreachable';

const props = defineProps<{
  status: ApiStatusState;
  /** Each dependency and its state, e.g. `{ postgres: 'ok', neo4j: 'error' }`. */
  checks?: Record<string, string>;
  /** The api's version, when known. */
  version?: string;
}>();

const LABELS: Record<ApiStatusState, string> = {
  ok: 'Working',
  degraded: 'Partly working',
  unreachable: 'Unreachable',
};

const label = computed(() => LABELS[props.status]);
const checkList = computed(() =>
  Object.entries(props.checks ?? {}).sort(([a], [b]) => a.localeCompare(b)),
);
</script>

<template>
  <section class="fs-api-status" :data-status="status" role="status" aria-live="polite">
    <p class="fs-api-status__summary">
      <span class="fs-api-status__dot" aria-hidden="true"></span>
      API status: <strong>{{ label }}</strong>
      <span v-if="version" class="fs-api-status__version">(version {{ version }})</span>
    </p>
    <p v-if="status === 'unreachable'" class="fs-api-status__hint">
      The app can't reach the API. Check that it is running.
    </p>
    <ul v-if="checkList.length" class="fs-api-status__checks">
      <li
        v-for="[name, state] in checkList"
        :key="name"
        :data-check="name"
        :data-state="state"
        class="fs-api-status__check"
      >
        {{ name }}: <strong>{{ state === 'ok' ? 'ok' : 'error' }}</strong>
      </li>
    </ul>
  </section>
</template>

<style scoped>
.fs-api-status {
  font-family: system-ui, sans-serif;
  line-height: 1.5;
}
.fs-api-status__summary {
  display: flex;
  align-items: center;
  gap: 0.5em;
  margin: 0;
}
.fs-api-status__dot {
  width: 0.75em;
  height: 0.75em;
  border-radius: 50%;
  background: #6b7280;
}
[data-status='ok'] .fs-api-status__dot {
  background: #15803d;
}
[data-status='degraded'] .fs-api-status__dot {
  background: #b45309;
}
[data-status='unreachable'] .fs-api-status__dot {
  background: #b91c1c;
}
.fs-api-status__hint,
.fs-api-status__checks {
  margin: 0.25em 0 0;
}
.fs-api-status__version {
  color: #4b5563;
}
</style>
