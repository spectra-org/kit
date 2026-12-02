# Fonts the minimal design loads by file: one variable font each.
{
    linkFarm,
    rubik,
    inter,
    geist-font,
    material-symbols,
}:
linkFarm "spectra-fonts" [
    {
        name = "Rubik.ttf";
        path = "${rubik}/share/fonts/truetype/Rubik[wght].ttf";
    }
    {
        name = "Inter.ttf";
        path = "${inter}/share/fonts/truetype/InterVariable.ttf";
    }
    {
        name = "Geist.ttf";
        path = "${geist-font}/share/fonts/truetype/Geist[wght].ttf";
    }
    {
        name = "MaterialSymbolsRounded.ttf";
        path = "${material-symbols}/share/fonts/truetype/MaterialSymbolsRounded[FILL,GRAD,opsz,wght].ttf";
    }
]
