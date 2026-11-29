<script lang="ts">
    import { invoke } from "@tauri-apps/api/core";
    import { open } from "@tauri-apps/plugin-dialog";
    import { onMount } from "svelte";

    let { onPathChange } = $props()

    let path: string = $state("");
    const getSetPath = async () => {
      let a = await open({
        multiple: false,
        directory: true,
      })

      a == null ? path = path : path = a
      onPathChange?.(path)
      await invoke("set_config", {k: "folder_path", v: path})
    }

</script>

<main class="w-screen h-screen flex flex-col justify-center items-center">
    <button onclick={() => {getSetPath()}} class="bg-gray-200 px-3 py-2 border">Select Music Folder</button>
    <h1>Selected path: {path}</h1>
</main>
