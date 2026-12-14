import { ref, onMounted, onUnmounted } from 'vue'

export function useNarrowScreen() {
  const query = window.matchMedia('(max-width: 768px)')
  const narrow = ref(query.matches)
  const update = (event) => { narrow.value = event.matches }

  onMounted(() => query.addEventListener('change', update))
  onUnmounted(() => query.removeEventListener('change', update))

  return narrow
}
