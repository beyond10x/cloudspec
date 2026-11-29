# 13. Actors

There are three sorts: a cluster operator, system actors (control plane, translator, instance, edge
gateway, release controller) and a client that acts in one scope. `blocks/13-actors/actors.yaml`
lists them; its page, 13. Actors blocks under Building blocks, shows what every actor is allowed to
do. A part outside the system takes kind `human` or `remote_agent`; neither is a block.
