<script setup>
import FieldRow from '@shared/components/FieldRow.vue'
import { inject, ref, watch } from 'vue'

const DEFAULT_INTERVAL = 5

const { state, set } = inject('inspector')

// Local draft so clearing the field while typing doesn't save a bogus value
const draft = ref(state.settings.interval)
watch(
  () => state.settings.interval,
  (value) => {
    if (value !== draft.value) draft.value = value
  },
)

const commit = () => {
  const value = Math.max(1, parseInt(draft.value, 10) || DEFAULT_INTERVAL)
  draft.value = value
  set('interval', value)
}
</script>

<template>
  <section>
    <h2>Polling</h2>
    <FieldRow label="Interval (s)">
      <input type="number" min="1" step="1" v-model="draft" @change="commit" />
    </FieldRow>
    <p class="hint">How often the state command re-runs while the key is visible.</p>
  </section>
</template>
