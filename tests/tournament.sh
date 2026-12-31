#!/bin/sh

N="$1"
T="$2"
S="$3"
F="$(date +"$T-%Y%m%d-%H%M%S.pgn")"
C="$(($(getconf _NPROCESSORS_ONLN) - 1))"

case "$T" in
  "stc") TC="10+0.1"; H="16" ;;
  "ltc") TC="60+0.6"; H="128" ;;
  "vltc") TC="120+1.2"; H="256" ;;
  *) exit ;;
esac

case "$S" in
  "non-regression") E0="-10"; E1="0" ;;
  "gainer")         E0="0"; E1="10" ;;
  *)                E0="0"; E1="10" ;;
esac

if [ "$N" = "sprt" ]; then
  # Usage: sh tournament.sh sprt {stc|ltc}
  fastchess -tournament gauntlet -rounds "10000" -concurrency "$C" -repeat \
    -ratinginterval 20 -recover -pgnout file="$F" \
    -sprt elo0="$E0" elo1="$E1" alpha=0.05 beta=0.05 \
    -resign movecount=3 score=1000 -draw movenumber=40 movecount=8 score=10 \
    -openings file=8moves_v3.pgn format=pgn order=random \
    -engine cmd="littlewing-new" proto=uci name="Little Wing (new)" \
    -engine cmd="littlewing-old" proto=uci name="Little Wing (old)" \
    -each tc="$TC" option.Hash="$H"
else
  # Usage: sh tournament.sh <number> {stc|ltc}
  cutechess-cli -tournament gauntlet -rounds "$N" -concurrency "$C" -repeat \
    -ratinginterval 20 -recover -pgnout "$F" -games 2 \
    -resign movecount=3 score=1000 -draw movenumber=40 movecount=8 score=10 \
    -openings file=8moves_v3.pgn format=pgn order=random \
    -engine cmd="littlewing-0.8.1-33-gcf1f01d" proto=uci name="Little Wing 0.8.1-33-gcf1f01d (UCI)" \
    -engine cmd="crafty" proto=xboard whitepov initstr="hash ${H}M" name="Crafty 19.19" \
    -engine cmd="fruit" proto=uci name="Fruit 2.1" \
    -engine cmd="ethereal" proto=uci name="Ethereal 8.19" \
    -engine cmd="akimbo" proto=uci name="Akimbo 0.3.0" \
    -engine cmd="stash-v21" proto=uci name="Stash 21.0" \
    -engine cmd="stash-v20" proto=uci name="Stash 20.0" \
    -engine cmd="stash-v19" proto=uci name="Stash 19.0" \
    -engine cmd="stash-v18" proto=uci name="Stash 18.0" \
    -engine cmd="sungorus" proto=uci name="Sungorus 1.4" \
    -each tc="$TC" option.Hash="$H"
    #-engine cmd="spacedog" proto=uci name="Spacedog 0.97.7" \
    #-engine cmd="foxsee" proto=uci name="FoxSEE 8.2" \
    #-engine cmd="robocide" proto=uci name="Robocide 0.1" \
    #-engine cmd="achillees" proto=uci name="Achillees 1.0" \
    #-engine cmd="cadabra" proto=uci name="Cadabra 2.0.1" \
    #-engine cmd="mora" proto=uci name="MORA 1.1.0" \
    #-engine cmd="odonata" proto=uci name="Odonata 0.4.0" \
    #-engine cmd="stash-v16" proto=uci name="Stash 16.0" \
    #-engine cmd="stash-v17" proto=uci name="Stash 17.0" \
    #-engine cmd="littlewing" proto=xboard option.memory="$H" name="Little Wing (XB)" \
fi
