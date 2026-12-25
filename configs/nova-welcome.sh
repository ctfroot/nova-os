# Yalnızca etkileşimli terminalde, oturum başına bir kez gösterilir.
# Kapatmak için: mkdir -p ~/.config/nova && touch ~/.config/nova/no-welcome
case $- in
    *i*)
        if [ -t 1 ] && [ -z "${NOVA_WELCOMED:-}" ] && [ ! -e "$HOME/.config/nova/no-welcome" ]; then
            export NOVA_WELCOMED=1
            if command -v novactl >/dev/null 2>&1; then
                novactl welcome
            fi
        fi
        ;;
esac
