<script setup>
import FieldRow from '@shared/components/FieldRow.vue'
import { useCommitOnChange } from '@shared/composables/useCommitOnChange'
import { inject } from 'vue'

const props = defineProps({
  label: { type: String, required: true },
  field: { type: String, required: true },
  placeholder: { type: String, default: '' },
})

const { state, set } = inject('inspector')

const { draft, onChange } = useCommitOnChange(
  () => state.settings[props.field],
  (value) => set(props.field, value),
)
</script>

<template>
  <FieldRow :label="label">
    <input type="text" class="mono" v-model="draft" :placeholder="placeholder" spellcheck="false" @change="onChange" />
  </FieldRow>
</template>

<style scoped>
.mono {
  font-family: ui-monospace, "DejaVu Sans Mono", monospace;
  font-size: 12px;
}
</style>
