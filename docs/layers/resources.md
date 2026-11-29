# 4. Resources

- **4 resources**: volumes, snapshots, filesystems, buckets, artifacts by digest.

## Volumes of a workload

A `resources` part of kind `volume` (`cloud.resources.Volume`) names the workload that mounts it
by containment, with `size`, `access` (`read_write_once`, the default, `read_only_many`,
`read_write_many`) and `mount`, the absolute path it is mounted at in each instance:

| containment | what | holder in `blocks/` | Kubernetes |
|---|---|---|---|
| `per: <workload>` | one volume for each instance of the workload | `cloud.claims.InstanceHolder` | a StatefulSet with one `volumeClaimTemplate` per volume |
| `in: <workload>` | one volume of the workload, mounted by every instance | `cloud.claims.ComponentHolder` | one PersistentVolumeClaim `<volume>` in the workload's namespace, a pod volume of it and a container mount at `mount`; the workload object stays what its shape makes it |

`generate kubernetes` refuses a volume `in` a workload of access `read_write_once` when more than
one pod of the workload mounts it (`volume_shared_read_write_once`, naming the volume and the
workload): more than one replica, or shape `daemon`. A `resources` part that is `per` no
workload and `in` no workload (a PersistentVolumeClaim `translate kubernetes` read that several
workloads mount, `in` its scope) has no Kubernetes form in this slice (`resource_unmapped`). The manifest check expects the
PersistentVolumeClaim of each volume `in` a workload (`object_missing`, with the volume as
`part`) and its mount in the workload object (`shared_volume_unmounted`, § Layout).

`translate agenticspec` maps every entry of a unit's `claims.volumes`: `per_instance: true` to a
volume `per` the unit's workload, `per_instance: false` to a volume `in` it. A claim named after a
part the unit packs is that part's volume; any other claim (`<unit>-state`) is a volume of the
claim's name. `writers` are parts the unit packs, all run by the one workload that mounts the
volume: the coverage notes them, and refuses a writer the unit does not pack
(`volume_writer_outside`). A claim without `name` or `per_instance` (`volume_form`), with a name
of a unit or of a part the unit does not pack (`volume_name_taken`), or without an absolute
`mount` in the newer bundle format (`volume_mount_relative`, `volume_mount_missing`) is refused.
